//! Control-flow rules from Fall Damage, Spawn Bots 2.0 and the Overchess sample.

use ow_workshop::data::{Button, Hero as H, Impulse, Relativity, Wait};
use ow_workshop::values as v;
use ow_workshop::{
    Action, ActionId, BasicRule, CompareOp, Event, Global, Globals, Hero, Lobby, Mode, ModifyOp,
    PlayerEvent, PlayerVar, Players, Profile, Rule, Value, Workshop, script,
};
use ow_workshop_golden::{normalize, reference_file};

#[derive(Globals)]
struct G {
    #[var(name = "KNOCKBACK_CREDIT_TIME")]
    knockback_credit_time: Global,
    #[var(name = "BUILDABLE_ULTS")]
    buildable_ults: Global,
    #[var(name = "TRANSFORMATIVE_ULTS")]
    transformative_ults: Global,
    #[var(name = "sellingActive")]
    selling_active: Global,
    #[var(name = "roundEnded")]
    round_ended: Global,
    #[var(name = "sellingRan")]
    selling_ran: Global,
    #[var(name = "roundsCompleted")]
    rounds_completed: Global,
}

#[derive(Players)]
struct P {
    #[var(name = "recentKnockbacker")]
    recent_knockbacker: PlayerVar,
    #[var(name = "pressButton")]
    press_button: PlayerVar,
    #[var(name = "buttonToPress")]
    button_to_press: PlayerVar,
    #[var(name = "pointOffset")]
    point_offset: PlayerVar,
    #[var(name = "members")]
    members: PlayerVar,
    #[var(name = "turnIndex")]
    turn_index: PlayerVar,
    #[var(name = "chooser")]
    chooser: PlayerVar,
    #[var(name = "botSlots")]
    bot_slots: PlayerVar,
    #[var(name = "optionBots")]
    option_bots: PlayerVar,
    #[var(name = "optionPositions")]
    option_positions: PlayerVar,
    #[var(name = "isBuyer")]
    is_buyer: PlayerVar,
    #[var(name = "options")]
    options: PlayerVar,
    #[var(name = "levelOrder")]
    level_order: PlayerVar,
    #[var(name = "level2Count")]
    level2_count: PlayerVar,
    #[var(name = "optionLevels")]
    option_levels: PlayerVar,
    #[var(name = "facingAngle")]
    facing_angle: PlayerVar,
    #[var(name = "rowCenter")]
    row_center: PlayerVar,
    #[var(name = "optionIndex")]
    option_index: PlayerVar,
    #[var(name = "optionPosition")]
    option_position: PlayerVar,
    #[var(name = "isShopBot")]
    is_shop_bot: PlayerVar,
    #[var(name = "botLevel")]
    bot_level: PlayerVar,
    #[var(name = "messageIndex")]
    message_index: PlayerVar,
    #[var(name = "priceTextId")]
    price_text_id: PlayerVar,
}

fn me() -> Value {
    Value::event_player()
}

fn record_knockback(g: &G, p: &P) -> BasicRule {
    BasicRule {
        conditions: vec![v::attacker().is(CompareOp::Ne, me())],
        actions: vec![
            Action::wait(0.016).commented(
                "delay by one tick to ignore cases where the booped player never becomes airborne",
            ),
            Action::when(
                !v::is_on_ground(me()),
                [
                    p.recent_knockbacker.set(me(), v::attacker()),
                    Action::wait_with(g.knockback_credit_time.get(), Wait::RestartWhenTrue),
                    p.recent_knockbacker.set(me(), Value::null()),
                ],
            ),
        ],
        ..BasicRule::new(
            "Record Last Source of Knockback",
            Event::player(PlayerEvent::PlayerReceivedKnockback),
        )
    }
}

fn start_holding_button(g: &G, p: &P) -> BasicRule {
    let button = |b: Button| Value::from(b);
    let hero = || v::hero_of(me());
    let branch = Action::when(
        v::and(
            v::array_contains(g.buildable_ults.get(), hero()),
            p.button_to_press.of(me()).equals(button(Button::Ultimate)),
        ),
        [
            Action::call(ActionId::ForceButtonPress, [me(), button(Button::Ultimate)]),
            Action::wait(1),
            Action::call(
                ActionId::ForceButtonPress,
                [me(), button(Button::PrimaryFire)],
            ),
        ],
    )
    .or_else([Action::when(
        v::and(
            v::array_contains(g.transformative_ults.get(), hero()),
            v::is_using_ultimate(me()),
        ),
        [Action::call(
            ActionId::StartForcingButton,
            [
                me(),
                v::if_then_else(
                    hero().equals(v::hero(H::Sojourn)),
                    button(Button::SecondaryFire),
                    button(Button::PrimaryFire),
                ),
            ],
        )],
    )
    .commented("special case: heroes with transformative ults")])
    .or_else([Action::call(
        ActionId::StartForcingButton,
        [me(), p.button_to_press.of(me())],
    )]);
    BasicRule {
        conditions: vec![
            v::is_dummy_bot(me()).is_true(),
            p.press_button.of(me()).is_true(),
        ],
        actions: vec![branch.commented("special case: heroes who need to place ults")],
        ..BasicRule::new("Actually Start Holding Button", Event::each_player())
    }
}

fn keep_off_point(p: &P) -> BasicRule {
    let objective = || v::objective_position(v::objective_index());
    let offset = || p.point_offset.of(me());
    let along =
        |axis: fn(Value) -> Value| v::subtract(axis(v::position_of(me())), axis(objective()));
    let x = |value: Value| v::x_component_of(value);
    let z = |value: Value| v::z_component_of(value);
    BasicRule {
        conditions: vec![v::is_dummy_bot(me()).is_false()],
        actions: vec![Action::repeat_while(
            true.into(),
            [
                p.point_offset.set(me(), v::vector(along(x), 0, along(z))),
                Action::when(
                    v::magnitude_of(offset()).lt(14),
                    [Action::call(
                        ActionId::ApplyImpulse,
                        [
                            me(),
                            v::if_then_else(
                                v::magnitude_of(offset()).gt(0.01),
                                v::normalize(offset()),
                                v::left(),
                            ),
                            12.into(),
                            Relativity::ToWorld.into(),
                            Impulse::CancelContraryMotionXyz.into(),
                        ],
                    )],
                ),
                Action::wait(0.1),
            ],
        )],
        ..BasicRule::new("Keep players off the point", Event::each_player())
    }
}

fn heroes(list: &[H]) -> Value {
    v::array(list.iter().map(|&h| v::hero(h)))
}

fn numbers(list: &[i32]) -> Value {
    v::array(list.iter().map(|&n| n.into()))
}

#[allow(clippy::too_many_lines)]
fn buying_phase_turns(g: &G, p: &P) -> BasicRule {
    let humans = || {
        v::filtered_array(
            v::all_players(v::team_of(me())),
            !v::is_dummy_bot(v::current_array_element()),
        )
    };
    let mine = |var: &PlayerVar| var.of(me());
    let chooser = || mine(&p.chooser);
    let solo = || v::count_of(mine(&p.members)).equals(1);
    let at = |array: &PlayerVar, index: &PlayerVar| v::value_in_array(mine(array), mine(index));
    let last = v::last_created_entity;

    let tanks = [H::Winston, H::Orisa, H::Reinhardt];
    let damage = [H::Genji, H::Reaper, H::Hanzo, H::Mei, H::Junkrat, H::Pharah];
    let support = [H::Ana, H::Lucio, H::Mercy, H::Brigitte];
    let all: Vec<H> = [&tanks[..], &damage, &support].concat();
    let pick = |list: &[H]| v::random_value_in_array(heroes(list));
    let options = v::randomized_array(v::array([
        pick(&tanks),
        pick(&damage),
        pick(&support),
        pick(&all),
        pick(&all),
    ]));
    let rounds = || g.rounds_completed.get();
    let spread = v::multiply(
        v::multiply(
            v::subtract(
                mine(&p.option_index),
                v::divide(v::subtract(v::count_of(mine(&p.options)), 1), 2),
            ),
            2.5,
        ),
        v::direction_from_angles(v::add(mine(&p.facing_angle), 90), 0),
    );
    let spawn_option = p.option_index.for_range(
        me(),
        0,
        v::count_of(mine(&p.options)),
        1,
        [
            p.option_position
                .set(me(), v::add(mine(&p.row_center), spread)),
            Action::call(
                ActionId::CreateDummy,
                [
                    at(&p.options, &p.option_index),
                    v::team_of(me()),
                    (-1).into(),
                    mine(&p.option_position),
                    v::direction_towards(mine(&p.option_position), v::position_of(chooser())),
                ],
            ),
            p.is_shop_bot.set(last(), true),
            p.bot_level
                .set(last(), at(&p.option_levels, &p.option_index)),
            p.option_bots.modify(me(), ModifyOp::AppendToArray, last()),
            p.bot_slots
                .modify(me(), ModifyOp::AppendToArray, v::slot_of(last())),
            p.option_positions
                .modify(me(), ModifyOp::AppendToArray, mine(&p.option_position)),
        ],
    );
    let offer = Action::when(
        solo(),
        [
            p.is_buyer.set(chooser(), true),
            p.options.set(me(), options),
            p.level_order
                .set(me(), v::randomized_array(numbers(&[0, 1, 2, 3, 4]))),
            p.level2_count.set(
                me(),
                v::if_then_else(
                    rounds().equals(0),
                    v::random_integer(0, 1),
                    v::min(v::add(rounds(), 1), 4),
                ),
            ),
            p.option_levels.set(
                me(),
                v::mapped_array(
                    numbers(&[0, 1, 2, 3, 4]),
                    v::if_then_else(
                        v::index_of_array_value(mine(&p.level_order), v::current_array_element())
                            .lt(mine(&p.level2_count)),
                        2,
                        1,
                    ),
                ),
            ),
            p.facing_angle.set(
                me(),
                v::horizontal_angle_from_direction(v::facing_direction_of(chooser())),
            ),
            p.row_center.set(
                me(),
                v::add(
                    v::position_of(chooser()),
                    v::multiply(5, v::direction_from_angles(mine(&p.facing_angle), 0)),
                ),
            ),
            spawn_option,
        ],
    );
    let announce = p.message_index.for_range(
        me(),
        0,
        6,
        1,
        [
            Action::call(
                ActionId::BigMessage,
                [chooser(), Value::string("Select your heroes", [])],
            ),
            Action::call(
                ActionId::BigMessage,
                [
                    v::remove_from_array(mine(&p.members), chooser()),
                    Value::string("{0} selecting heroes", [chooser()]),
                ],
            ),
            Action::wait(5),
        ],
    );
    let clean_up = p.option_index.for_range(
        me(),
        0,
        v::count_of(mine(&p.bot_slots)),
        1,
        [Action::when(
            at(&p.bot_slots, &p.option_index).ge(0),
            [
                Action::call(
                    ActionId::DestroyInWorldText,
                    [p.price_text_id.of(at(&p.option_bots, &p.option_index))],
                ),
                Action::call(
                    ActionId::DestroyDummy,
                    [v::team_of(me()), at(&p.bot_slots, &p.option_index)],
                ),
            ],
        )],
    );
    let turn = p.turn_index.for_range(
        me(),
        0,
        v::count_of(mine(&p.members)),
        1,
        [
            p.chooser.set(me(), at(&p.members, &p.turn_index)),
            p.bot_slots.set(me(), v::empty_array()),
            p.option_bots.set(me(), v::empty_array()),
            p.option_positions.set(me(), v::empty_array()),
            offer,
            announce,
            clean_up,
            Action::when(solo(), [p.is_buyer.set(chooser(), false)]),
        ],
    );
    BasicRule {
        conditions: vec![
            v::is_in_setup().is_true(),
            g.selling_active.get().is_false(),
            v::or(!g.round_ended.get(), g.selling_ran.get()).is_true(),
            v::is_dummy_bot(me()).is_false(),
            me().is(CompareOp::Eq, v::first_of(humans())),
        ],
        actions: vec![p.members.set(me(), humans()), turn],
        ..BasicRule::new("Buying phase turns", Event::each_player())
    }
}

struct ControlFlow;

impl Workshop for ControlFlow {
    const NAME: &'static str = "Control flow";
    const DESCRIPTION: &'static str = "Excerpts";
    type Globals = G;
    type Players = P;

    fn lobby() -> Lobby {
        Lobby::new()
    }
    fn modes() -> Vec<Mode> {
        Vec::new()
    }
    fn heroes() -> Vec<Hero> {
        Vec::new()
    }
    fn rules(&self, g: &G, p: &P) -> Vec<Box<dyn Rule>> {
        vec![
            Box::new(record_knockback(g, p)),
            Box::new(start_holding_button(g, p)),
            Box::new(keep_off_point(p)),
            Box::new(buying_phase_turns(g, p)),
        ]
    }
}

/// The text of the rule called `name` in `script`, up to its closing brace.
fn rule_text(script: &str, name: &str) -> String {
    let header = format!("rule (\"{name}\") {{");
    let start = script
        .find(&header)
        .unwrap_or_else(|| panic!("no rule {name}"));
    let end = script[start..].find("\n}").expect("unclosed rule") + start + 2;
    script[start..end].to_owned()
}

const KNOCKBACK: &str = r#"rule ("Record Last Source of Knockback") {
    event {
        Player Received Knockback;
        All;
        All;
    }
    conditions {
        Attacker != Event Player;
    }
    actions {
        "delay by one tick to ignore cases where the booped player never becomes airborne"
        Wait(0.016, Ignore Condition);
        If(Not(Is On Ground(Event Player)));
            Set Player Variable(Event Player, recentKnockbacker, Attacker);
            Wait(Global.KNOCKBACK_CREDIT_TIME, Restart When True);
            Set Player Variable(Event Player, recentKnockbacker, Null);
    }
}"#;

const HOLD_BUTTON: &str = r#"rule ("Actually Start Holding Button") {
    event {
        Ongoing - Each Player;
        All;
        All;
    }
    conditions {
        Is Dummy Bot(Event Player) == True;
        (Event Player).pressButton == True;
    }
    actions {
        "special case: heroes who need to place ults"
        If(And(Array Contains(Global.BUILDABLE_ULTS, Hero Of(Event Player)), Compare((Event Player).buttonToPress, ==, Button(Ultimate))));
            Press Button(Event Player, Button(Ultimate));
            Wait(1, Ignore Condition);
            Press Button(Event Player, Button(Primary Fire));
        "special case: heroes with transformative ults"
        Else If(And(Array Contains(Global.TRANSFORMATIVE_ULTS, Hero Of(Event Player)), Is Using Ultimate(Event Player)));
            Start Holding Button(Event Player, If-Then-Else(Compare(Hero Of(Event Player), ==, Hero(Sojourn)), Button(Secondary Fire), Button(Primary Fire)));
        Else;
            Start Holding Button(Event Player, (Event Player).buttonToPress);
    }
}"#;

fn overchess() -> String {
    let path = format!(
        "{}/../examples/samples/overchess.owmod",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path).unwrap()
}

fn assert_rule(generated: &str, reference: &str, name: &str) {
    let ours = normalize(&rule_text(generated, name));
    let theirs = normalize(&rule_text(reference, name));
    assert_eq!(ours, theirs, "rule {name}");
}

#[test]
fn reproduces_the_fall_damage_and_spawn_bots_rules() {
    let generated = script(&ControlFlow, Profile::Release);
    assert_rule(&generated, KNOCKBACK, "Record Last Source of Knockback");
    assert_rule(&generated, HOLD_BUTTON, "Actually Start Holding Button");
}

#[test]
fn reproduces_the_overchess_rules() {
    let generated = script(&ControlFlow, Profile::Release);
    let sample = overchess();
    assert_rule(&generated, &sample, "Keep players off the point");
    assert_rule(&generated, &sample, "Buying phase turns");
}

#[test]
fn debug_output_keeps_the_else_if_comment() {
    let generated = script(&ControlFlow, Profile::Debug);
    let rule = rule_text(&generated, "Actually Start Holding Button");
    assert!(
        rule.contains(
            "        \"special case: heroes with transformative ults\"\n        Else If(And("
        ),
        "{rule}"
    );
}

/// The excerpts above, checked against the full references when `OW_REFERENCE_DIR` is set.
#[test]
fn excerpts_match_the_references() {
    for (file, excerpt, name) in [
        (
            "Fall Damage/FallDamage.txt",
            KNOCKBACK,
            "Record Last Source of Knockback",
        ),
        (
            "Spawn Bots 2.0/SpawnBots2.0.txt",
            HOLD_BUTTON,
            "Actually Start Holding Button",
        ),
    ] {
        let Some(reference) = reference_file(file) else {
            return;
        };
        assert_rule(excerpt, &reference, name);
    }
}

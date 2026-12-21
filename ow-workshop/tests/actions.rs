//! Action constructors print the same text as the reference scripts.
//!
//! Each line below is copied from a Marblr reference script or the Overchess
//! sample. Block actions also print their `End;`.

use std::collections::HashSet;

use ow_workshop::actions::*;
use ow_workshop::data::{
    Beam, Button, ChaseRateReeval, ChaseTimeReeval, Clip, Color, DynamicEffect, Effect,
    EffectReeval, Gamemode, Hero, HudPosition, HudReeval, Icon, Impulse, ModifyOp,
    ProgressHudReeval, Projectile, ProjectileEffectReeval, Relativity, SpecVisibility, Status,
    Team, Throttle, ThrottleReeval, Wait, WorldTextReeval,
};
use ow_workshop::values::{
    add, all_heroes, all_players, attacker, button, color, compare, custom_color,
    direction_from_angles, divide, evaluate_once, event_player, facing_direction_of, forward,
    game_mode, has_status, host_player, icon_string, if_then_else, is_dead, is_in_setup,
    last_created_entity, left, local_player, magnitude_of, multiply, normalize, not, null, or,
    position_of, remove_from_array, sine_from_radians, slot_of, subtract, team_of,
    total_time_elapsed, true_, value_in_array, vector,
};
use ow_workshop::{Action, ActionId, CompareOp, Global, PlayerVar, Value};

fn global(name: &'static str) -> Global {
    Global {
        name,
        index: 0,
        pinned: false,
        debug: None,
    }
}

fn player_var(name: &'static str) -> PlayerVar {
    PlayerVar {
        name,
        index: 0,
        pinned: false,
        debug: None,
    }
}

fn ep() -> Value {
    event_player()
}

/// `Custom String("text", Null, Null, Null)`, as the editor pads it.
fn padded(text: &str) -> Value {
    Value::string(text, [null(), null(), null()])
}

fn assert_text<S: AsRef<str>>(cases: Vec<(Action, S)>) {
    for (action, text) in cases {
        assert_eq!(action.to_string(), text.as_ref());
    }
}

#[test]
fn every_action_has_a_constructor() {
    let covered: HashSet<_> = COVERED.iter().chain(STRUCTURAL).collect();
    assert_eq!(
        covered.len(),
        COVERED.len() + STRUCTURAL.len(),
        "an action is listed twice"
    );
    for id in ActionId::ALL {
        assert!(covered.contains(id), "no constructor for {id:?}");
    }
}

#[test]
fn actions_without_arguments() {
    assert_text(vec![
        (abort(), "Abort;"),
        (loop_(), "Loop;"),
        (loop_if_condition_is_true(), "Loop If Condition Is True;"),
        (destroy_all_dummy_bots(), "Destroy All Dummy Bots;"),
        (destroy_all_effects(), "Destroy All Effects;"),
        (destroy_all_hud_text(), "Destroy All HUD Text;"),
        (destroy_all_in_world_text(), "Destroy All In-World Text;"),
        (
            disable_inspector_recording(),
            "Disable Inspector Recording;",
        ),
        (enable_inspector_recording(), "Enable Inspector Recording;"),
        (start_game_mode(), "Start Game Mode;"),
    ]);
}

#[test]
fn player_setting_actions() {
    let echo_ammo_primary = player_var("echoAmmoPrimary");
    let rot = player_var("rot");
    assert_text(vec![
        (
            allow_button(ep(), button(Button::Reload)),
            "Allow Button(Event Player, Button(Reload));",
        ),
        (
            disallow_button(ep(), button(Button::Reload)),
            "Disallow Button(Event Player, Button(Reload));",
        ),
        (
            press_button(ep(), button(Button::Reload)),
            "Press Button(Event Player, Button(Reload));",
        ),
        (
            set_ability_1_enabled(ep(), true),
            "Set Ability 1 Enabled(Event Player, True);",
        ),
        (
            set_ability_2_enabled(ep(), true),
            "Set Ability 2 Enabled(Event Player, True);",
        ),
        (
            set_ability_cooldown(all_players(Team::All), Button::Jump, 0),
            "Set Ability Cooldown(All Players(All Teams), Button(Jump), 0);",
        ),
        (
            set_ammo(ep(), 0, echo_ammo_primary.of(ep())),
            "Set Ammo(Event Player, 0, (Event Player).echoAmmoPrimary);",
        ),
        (
            set_damage_dealt(ep(), 0),
            "Set Damage Dealt(Event Player, 0);",
        ),
        (
            set_damage_received(ep(), 0),
            "Set Damage Received(Event Player, 0);",
        ),
        (
            set_healing_dealt(ep(), 0),
            "Set Healing Dealt(Event Player, 0);",
        ),
        (
            set_healing_received(ep(), 0),
            "Set Healing Received(Event Player, 0);",
        ),
        (
            set_facing(ep(), rot.of(ep()), Relativity::ToWorld),
            "Set Facing(Event Player, (Event Player).rot, To World);",
        ),
        (set_move_speed(ep(), 5), "Set Move Speed(Event Player, 5);"),
        (
            set_player_allowed_heroes(ep(), all_heroes()),
            "Set Player Allowed Heroes(Event Player, All Heroes);",
        ),
        (
            set_primary_fire_enabled(ep(), true),
            "Set Primary Fire Enabled(Event Player, True);",
        ),
        (
            set_secondary_fire_enabled(ep(), true),
            "Set Secondary Fire Enabled(Event Player, True);",
        ),
        (
            set_reload_enabled(ep(), true),
            "Set Reload Enabled(Event Player, True);",
        ),
        (
            set_ultimate_ability_enabled(ep(), false),
            "Set Ultimate Ability Enabled(Event Player, False);",
        ),
        (
            set_ultimate_charge(ep(), 100),
            "Set Ultimate Charge(Event Player, 100);",
        ),
        (
            disable_movement_collision_with_environment(ep(), true),
            "Disable Movement Collision With Environment(Event Player, True);",
        ),
        (
            enable_movement_collision_with_environment(ep()),
            "Enable Movement Collision With Environment(Event Player);",
        ),
        (
            disable_movement_collision_with_players(last_created_entity()),
            "Disable Movement Collision With Players(Last Created Entity);",
        ),
    ]);
}

#[test]
fn player_movement_and_input_actions() {
    let pos = player_var("pos");
    let button_to_press = player_var("buttonToPress");
    let point_offset = player_var("pointOffset");
    let dummies = global("dummies");
    let buttons = global("BUTTONS");
    let i = global("i");
    let impulse_direction = if_then_else(
        compare(magnitude_of(point_offset.of(ep())), CompareOp::Gt, 0.01),
        normalize(point_offset.of(ep())),
        left(),
    );
    assert_text(vec![
        (
            apply_impulse(
                ep(),
                impulse_direction,
                12,
                Relativity::ToWorld,
                Impulse::CancelContraryMotionXyz,
            ),
            "Apply Impulse(Event Player, If-Then-Else(Compare(Magnitude Of((Event Player).pointOffset), >, 0.01), Normalize((Event Player).pointOffset), Left), 12, To World, Cancel Contrary Motion XYZ);",
        ),
        (
            teleport(ep(), pos.of(ep())),
            "Teleport(Event Player, (Event Player).pos);",
        ),
        (
            start_holding_button(ep(), button_to_press.of(ep())),
            "Start Holding Button(Event Player, (Event Player).buttonToPress);",
        ),
        (
            stop_holding_button(dummies.get(), value_in_array(&buttons, &i)),
            "Stop Holding Button(Global.dummies, Value In Array(Global.BUTTONS, Global.i));",
        ),
        (
            start_throttle_in_direction(
                ep(),
                forward(),
                1,
                Relativity::ToPlayer,
                Throttle::ReplaceExisting,
                ThrottleReeval::None,
            ),
            "Start Throttle In Direction(Event Player, Forward, 1, To Player, Replace existing throttle, None);",
        ),
        (
            stop_throttle_in_direction(ep()),
            "Stop Throttle In Direction(Event Player);",
        ),
    ]);
}

#[test]
fn game_and_player_lifecycle_actions() {
    let player_entities = global("g_PlayerEntities");
    let entity_hit = player_var("entityHit");
    let recent_knockbacker = player_var("recentKnockbacker");
    let fall_damage = player_var("fallDamage");
    let name = format!("{}〼", "_".repeat(126));
    let line =
        format!("Start Forcing Dummy Bot Name(Last Created Entity, Custom String(\"{name}\"));");
    assert_text(vec![
        (
            create_dummy_bot(
                Hero::Ana,
                if_then_else(
                    compare(
                        ow_workshop::values::current_game_mode(),
                        CompareOp::Eq,
                        game_mode(Gamemode::Deathmatch),
                    ),
                    Team::All,
                    Team::One,
                ),
                false,
                null(),
                null(),
            ),
            "Create Dummy Bot(Hero(Ana), If-Then-Else(Compare(Current Game Mode, ==, Game Mode(Deathmatch)), All Teams, Team 1), False, Null, Null);",
        ),
        (
            destroy_dummy_bot(team_of(entity_hit.of(ep())), slot_of(entity_hit.of(ep()))),
            "Destroy Dummy Bot(Team Of((Event Player).entityHit), Slot Of((Event Player).entityHit));",
        ),
        (
            start_forcing_dummy_bot_name(last_created_entity(), Value::string(&name, [])),
            &line,
        ),
        (
            remove_player(remove_from_array(&player_entities, host_player())),
            "Remove Player(Remove From Array(Global.g_PlayerEntities, Host Player));",
        ),
        (
            damage(
                ep(),
                if_then_else(
                    recent_knockbacker.of(ep()).not_equals(null()),
                    recent_knockbacker.of(ep()),
                    ep(),
                ),
                fall_damage.of(ep()),
            ),
            "Damage(Event Player, If-Then-Else(Compare((Event Player).recentKnockbacker, !=, Null), (Event Player).recentKnockbacker, Event Player), (Event Player).fallDamage);",
        ),
        (
            declare_round_victory(team_of(host_player())),
            "Declare Round Victory(Team Of(Host Player));",
        ),
        (
            set_team_score(team_of(host_player()), 0),
            "Set Team Score(Team Of(Host Player), 0);",
        ),
        (set_match_time(0), "Set Match Time(0);"),
    ]);
}

#[test]
fn message_and_text_actions() {
    let avg0 = global("avg0");
    let avg1 = global("avg1");
    let hud_texts = global("hudTexts_mirror");
    let i = global("i");
    let vectors = global("vectors");
    let export_timer = global("exportTimer");
    let confirm_text_id = player_var("confirmTextId");
    assert_text(vec![
        (
            big_message(ep(), Value::string("Too many heroes", [])),
            "Big Message(Event Player, Custom String(\"Too many heroes\"));",
        ),
        (
            small_message(
                host_player(),
                Value::string(
                    "  {0} Successfully exported ammo packs!",
                    [icon_string(Icon::Happy), null(), null()],
                ),
            ),
            "Small Message(Host Player, Custom String(\"  {0} Successfully exported ammo packs!\", Icon String(Happy), Null, Null));",
        ),
        (
            create_hud_text(
                all_players(Team::All),
                null(),
                null(),
                &avg0,
                HudPosition::Top,
                1,
                null(),
                null(),
                color(Color::Orange),
                HudReeval::Visibility,
                SpecVisibility::Default,
            ),
            "Create HUD Text(All Players(All Teams), Null, Null, Global.avg0, Top, 1, Null, Null, Color(Orange), Visible To, Default Visibility);",
        ),
        (
            destroy_hud_text(value_in_array(&hud_texts, &i)),
            "Destroy HUD Text(Value In Array(Global.hudTexts_mirror, Global.i));",
        ),
        (
            create_in_world_text(
                all_players(Team::All),
                padded("•"),
                &avg1,
                4,
                Clip::None,
                WorldTextReeval::Visibility,
                custom_color(110, 190, 255, 255),
                SpecVisibility::Always,
            ),
            "Create In-World Text(All Players(All Teams), Custom String(\"•\", Null, Null, Null), Global.avg1, 4, Do Not Clip, Visible To, Custom Color(110, 190, 255, 255), Visible Always);",
        ),
        (
            destroy_in_world_text(confirm_text_id.of(ep())),
            "Destroy In-World Text((Event Player).confirmTextId);",
        ),
        (
            create_progress_bar_hud_text(
                if_then_else(export_timer.get().gt(0), host_player(), null()),
                multiply(divide(&export_timer, 3), 100),
                padded("Hold to Export Ammo Packs..."),
                HudPosition::Top,
                10,
                custom_color(255, 160, 80, 255),
                color(Color::White),
                ProgressHudReeval::VisibilityAndValues,
                SpecVisibility::Default,
            ),
            "Create Progress Bar HUD Text(If-Then-Else(Compare(Global.exportTimer, >, 0), Host Player, Null), Multiply(Divide(Global.exportTimer, 3), 100), Custom String(\"Hold to Export Ammo Packs...\", Null, Null, Null), Top, 10, Custom Color(255, 160, 80, 255), Color(White), Visible To and Values, Default Visibility);",
        ),
        (
            log_to_inspector(value_in_array(&vectors, &i)),
            "Log To Inspector(Value In Array(Global.vectors, Global.i));",
        ),
    ]);
}

#[test]
fn effect_actions() {
    let avg0 = global("avg0");
    let points = global("arrayPointsAll");
    let i = global("i");
    let positions = global("AMMO_PACK_POSITIONS");
    let timestamps = global("AMMO_PACK_TIMESTAMPS");
    let respawn_time = global("AMMO_PACK_RESPAWN_TIME");
    let ready = subtract(
        &respawn_time,
        subtract(
            total_time_elapsed(),
            value_in_array(&timestamps, evaluate_once(&i)),
        ),
    )
    .le(0);
    let marker_effect = player_var("markerEffect");
    let point = || value_in_array(&points, &i);
    let bob = add(
        0.3,
        multiply(sine_from_radians(multiply(total_time_elapsed(), 2)), 0.1),
    );
    assert_text(vec![
        (
            create_effect(
                all_players(Team::All),
                Effect::Sphere,
                color(Color::Orange),
                &avg0,
                0.25,
                EffectReeval::Visibility,
            ),
            "Create Effect(All Players(All Teams), Sphere, Color(Orange), Global.avg0, 0.25, Visible To);",
        ),
        (
            create_beam_effect(
                all_players(Team::All),
                Beam::Grapple,
                position_of(point()),
                add(
                    position_of(point()),
                    multiply(facing_direction_of(point()), 0.5),
                ),
                color(Color::White),
                EffectReeval::Visibility,
            ),
            "Create Beam Effect(All Players(All Teams), Grapple Beam, Position Of(Value In Array(Global.arrayPointsAll, Global.i)), Add(Position Of(Value In Array(Global.arrayPointsAll, Global.i)), Multiply(Facing Direction Of(Value In Array(Global.arrayPointsAll, Global.i)), 0.5)), Color(White), Visible To);",
        ),
        (
            create_projectile_effect(
                if_then_else(ready, all_players(Team::All), null()),
                Projectile::BaptisteBioticLauncher,
                local_player(),
                add(
                    value_in_array(&positions, evaluate_once(&i)),
                    vector(0, bob, 0),
                ),
                direction_from_angles(multiply(total_time_elapsed(), 80), -85),
                0.02,
                ProjectileEffectReeval::VisibilityPositionDirectionAndSize,
            ),
            "Create Projectile Effect(If-Then-Else(Compare(Subtract(Global.AMMO_PACK_RESPAWN_TIME, Subtract(Total Time Elapsed, Value In Array(Global.AMMO_PACK_TIMESTAMPS, Evaluate Once(Global.i)))), <=, 0), All Players(All Teams), Null), Baptiste Biotic Launcher, Local Player, Add(Value In Array(Global.AMMO_PACK_POSITIONS, Evaluate Once(Global.i)), Vector(0, Add(0.3, Multiply(Sine From Radians(Multiply(Total Time Elapsed, 2)), 0.1)), 0)), Direction From Angles(Multiply(Total Time Elapsed, 80), -85), 0.02, Visible To Position Direction and Size);",
        ),
        (
            play_effect(
                ep(),
                DynamicEffect::BuffImpactSound,
                color(Color::White),
                ep(),
                100,
            ),
            "Play Effect(Event Player, Buff Impact Sound, Color(White), Event Player, 100);",
        ),
        (
            destroy_effect(marker_effect.of(ep())),
            "Destroy Effect((Event Player).markerEffect);",
        ),
    ]);
}

#[test]
fn variable_actions() {
    let d = global("d");
    let setup_rot = global("setupRot");
    let i = global("i");
    let stats_kills = global("stats_Kills");
    let export_timer = global("exportTimer");
    let timer = global("timer");
    let roll_back_time = global("ROLL_BACK_TIME");
    let t = player_var("t");
    let bot_slots = player_var("botSlots");
    let target_index = player_var("targetIndex");
    let hero_index = player_var("heroIndex");
    let purchased_levels = player_var("purchasedLevels");
    let merge_index = player_var("mergeIndex");
    assert_text(vec![
        (set_global_variable(&d, 0), "Set Global Variable(d, 0);"),
        (
            set_global_variable_at_index(&setup_rot, 0, vector(1, 0, 0)),
            "Set Global Variable At Index(setupRot, 0, Vector(1, 0, 0));",
        ),
        (
            set_player_variable(ep(), &t, 0),
            "Set Player Variable(Event Player, t, 0);",
        ),
        (
            set_player_variable_at_index(ep(), &bot_slots, target_index.of(ep()), -1),
            "Set Player Variable At Index(Event Player, botSlots, (Event Player).targetIndex, -1);",
        ),
        (
            modify_global_variable(&i, ModifyOp::Add, 1),
            "Modify Global Variable(i, Add, 1);",
        ),
        (
            modify_global_variable_at_index(
                &stats_kills,
                hero_index.of(attacker()),
                ModifyOp::Add,
                1,
            ),
            "Modify Global Variable At Index(stats_Kills, (Attacker).heroIndex, Add, 1);",
        ),
        (
            modify_player_variable(ep(), &hero_index, ModifyOp::Add, 1),
            "Modify Player Variable(Event Player, heroIndex, Add, 1);",
        ),
        (
            modify_player_variable_at_index(
                ep(),
                &purchased_levels,
                merge_index.of(ep()),
                ModifyOp::Add,
                1,
            ),
            "Modify Player Variable At Index(Event Player, purchasedLevels, (Event Player).mergeIndex, Add, 1);",
        ),
        (
            chase_global_variable_at_rate(&export_timer, 3, 1, ChaseRateReeval::None),
            "Chase Global Variable At Rate(exportTimer, 3, 1, None);",
        ),
        (
            chase_global_variable_over_time(&timer, 100, &roll_back_time, ChaseTimeReeval::None),
            "Chase Global Variable Over Time(timer, 100, Global.ROLL_BACK_TIME, None);",
        ),
        (
            chase_player_variable_at_rate(
                ep(),
                &t,
                999_999_999_999_999.0,
                1,
                ChaseRateReeval::None,
            ),
            "Chase Player Variable At Rate(Event Player, t, 999999999999999, 1, None);",
        ),
        (
            stop_chasing_global_variable(&timer),
            "Stop Chasing Global Variable(timer);",
        ),
        (
            stop_chasing_player_variable(ep(), &t),
            "Stop Chasing Player Variable(Event Player, t);",
        ),
    ]);
}

#[test]
fn flow_actions() {
    let selling_active = global("sellingActive");
    let s = global("s");
    let message_index = player_var("messageIndex");
    let coins = player_var("coins");
    let target_cost = player_var("targetCost");
    let fall_immunity_state = player_var("fallImmunityState");
    let skip_cond = or(
        or(is_dead(ep()), fall_immunity_state.of(ep()).not_equals(0)),
        or(
            has_status(ep(), Status::PhasedOut),
            has_status(ep(), Status::Invincible),
        ),
    );
    assert_text(vec![
        (call_subroutine("setup"), "Call Subroutine(setup);"),
        (wait(1, Wait::AbortWhenFalse), "Wait(1, Abort When False);"),
        (
            wait_until(not(&selling_active), 35),
            "Wait Until(Not(Global.sellingActive), 35);",
        ),
        (
            skip_if(skip_cond, 33),
            "Skip If(Or(Or(Is Dead(Event Player), Compare((Event Player).fallImmunityState, !=, 0)), Or(Has Status(Event Player, Phased Out), Has Status(Event Player, Invincible))), 33);",
        ),
        (if_(is_in_setup(), []), "If(Is In Setup);\nEnd;"),
        (
            if_(is_in_setup(), [abort()]).or_else([loop_()]),
            "If(Is In Setup);\n    Abort;\nElse;\n    Loop;\nEnd;",
        ),
        (
            if_(is_in_setup(), []).else_if(coins.of(ep()).ge(target_cost.of(ep())), []),
            "If(Is In Setup);\nElse If(Compare((Event Player).coins, >=, (Event Player).targetCost));\nEnd;",
        ),
        (while_(true_(), []), "While(True);\nEnd;"),
        (
            for_global_variable(&s, 0, 12, 1, [abort()]),
            "For Global Variable(s, 0, 12, 1);\n    Abort;\nEnd;",
        ),
        (
            for_player_variable(ep(), &message_index, 0, 6, 1, []),
            "For Player Variable(Event Player, messageIndex, 0, 6, 1);\nEnd;",
        ),
    ]);
}

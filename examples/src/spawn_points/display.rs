//! Draws each spawn point with its number, facing and team colour, then the
//! team averages and the objective.

use ow_workshop::actions::{
    create_beam_effect, create_effect, create_hud_text, create_in_world_text, destroy_all_effects,
    destroy_all_hud_text, destroy_all_in_world_text, for_global_variable, if_,
    modify_global_variable, set_global_variable, set_global_variable_at_index, wait,
};
use ow_workshop::data::{
    Beam, Button, Clip, Color, Effect, EffectReeval, Gamemode, HudPosition, HudReeval, ModifyOp,
    SpecVisibility, Team, Wait, WorldTextReeval,
};
use ow_workshop::values::{
    add, all_players, button, color, count_of, current_game_mode, custom_color, custom_string,
    distance_between, divide, empty_array, event_player, facing_direction_of, game_mode,
    has_spawned, if_then_else, input_binding_string, is_button_held, multiply, null,
    objective_index, objective_position, or, payload_position, position_of, spawn_points,
    value_in_array, vector,
};
use ow_workshop::{Action, BasicRule, Event, Global, Rule, Value};

use super::SpawnPointsGlobals;

pub fn rules(g: &SpawnPointsGlobals) -> Vec<Box<dyn Rule>> {
    vec![Box::new(instructions(g)), Box::new(display(g))]
}

fn everyone() -> Value {
    all_players(Team::All)
}

fn mode_is(mode: Gamemode) -> Value {
    current_game_mode().equals(game_mode(mode))
}

/// `Custom Color(r, g, b, 255)`.
fn opaque(r: impl Into<Value>, g: impl Into<Value>, b: impl Into<Value>) -> Value {
    custom_color(r, g, b, 255)
}

/// `base + i * (span / count)`: a channel that brightens along the loop.
fn ramp(base: i32, span: i32, i: &Global, count: &Global) -> Value {
    add(base, multiply(i, divide(span, count)))
}

fn instructions(g: &SpawnPointsGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![
            g.show_instructions.get().is_true(),
            has_spawned(event_player()).is_true(),
        ],
        actions: vec![create_hud_text(
            event_player(),
            null(),
            null(),
            custom_string(
                "Press INTERACT [{0}] to display spawn points.",
                [input_binding_string(button(Button::Interact))],
            ),
            HudPosition::Top,
            99,
            null(),
            null(),
            color(Color::White),
            HudReeval::VisibilityAndString,
            SpecVisibility::Default,
        )],
        ..BasicRule::new("Instruction Text", Event::each_player())
    }
}

fn display(g: &SpawnPointsGlobals) -> BasicRule {
    let mut actions = vec![
        set_global_variable(&g.show_instructions, false).commented("user knows the controls"),
        destroy_all_hud_text().commented("reset state"),
        destroy_all_in_world_text(),
        destroy_all_effects(),
    ];
    for array in [
        &g.array_points_team1,
        &g.array_points_team2,
        &g.array_points_all,
    ] {
        actions.push(set_global_variable(array, empty_array()));
    }
    for avg in [&g.avg0, &g.avg1, &g.avg2] {
        actions.push(set_global_variable(avg, vector(0, 0, 0)));
    }
    actions.push(wait(0.016, Wait::IgnoreCondition));
    actions.push(
        if_(
            or(
                mode_is(Gamemode::TeamDeathmatch),
                mode_is(Gamemode::Deathmatch),
            ),
            all_teams(g),
        )
        .or_else(by_team(g))
        .commented(
            "draw a visualization of spawn points in the level\n\
             in deathmatch maps, iterate though all spawns - otherwise separate by team",
        ),
    );
    BasicRule {
        conditions: vec![is_button_held(everyone(), button(Button::Interact)).is_true()],
        actions,
        ..BasicRule::new("Display Spawn Points", Event::OngoingGlobal)
    }
}

/// One loop over the spawn points of a team.
struct Points<'a> {
    array: &'a Global,
    avg: &'a Global,
    count: &'a Global,
    team: Team,
    label: Value,
    sort_order: Value,
    shade: Value,
    sphere: Color,
    text_drop: f64,
}

fn points(i: &Global, p: Points<'_>) -> Action {
    let point = || value_in_array(p.array, i);
    let at = || position_of(point());
    for_global_variable(
        i,
        0,
        p.count,
        1,
        [
            set_global_variable_at_index(p.array, i, value_in_array(spawn_points(p.team), i)),
            create_hud_text(
                everyone(),
                null(),
                null(),
                p.label,
                HudPosition::Left,
                p.sort_order,
                null(),
                null(),
                p.shade.clone(),
                HudReeval::Visibility,
                SpecVisibility::Always,
            ),
            create_in_world_text(
                everyone(),
                add(i, 1),
                at() + vector(0, -p.text_drop, 0),
                2,
                Clip::None,
                WorldTextReeval::Visibility,
                p.shade,
                SpecVisibility::Always,
            ),
            create_effect(
                everyone(),
                Effect::Sphere,
                color(p.sphere),
                at(),
                0.25,
                EffectReeval::Visibility,
            ),
            create_beam_effect(
                everyone(),
                Beam::Grapple,
                at(),
                at() + facing_direction_of(point()) * 0.5,
                color(Color::White),
                EffectReeval::Visibility,
            ),
            modify_global_variable(p.avg, ModifyOp::Add, at()),
            wait(0.064, Wait::IgnoreCondition),
        ],
    )
}

/// `[n] position` or `[n] position • facing` for the current point.
fn label(i: &Global, array: &Global, facing: bool) -> Value {
    let point = || value_in_array(array, i);
    let mut args = vec![add(i, 1), position_of(point())];
    if facing {
        args.push(facing_direction_of(point()));
    }
    let text = if facing {
        "[{0}] {1} • {2}"
    } else {
        "[{0}] {1}"
    };
    custom_string(text, args)
}

fn all_teams(g: &SpawnPointsGlobals) -> Vec<Action> {
    let shade = || ramp(180, 64, &g.i, &g.n0);
    vec![
        set_global_variable(&g.n0, count_of(spawn_points(Team::All))),
        points(
            &g.i,
            Points {
                array: &g.array_points_all,
                avg: &g.avg0,
                count: &g.n0,
                team: Team::All,
                label: label(&g.i, &g.array_points_all, false),
                sort_order: g.i.get()
                    + count_of(&g.array_points_team1)
                    + count_of(&g.array_points_team2),
                shade: opaque(shade(), shade(), shade()),
                sphere: Color::White,
                text_drop: 0.75,
            },
        )
        .commented("All Teams"),
        modify_global_variable(&g.avg0, ModifyOp::Divide, &g.n0),
        create_effect(
            everyone(),
            Effect::Sphere,
            color(Color::Orange),
            &g.avg0,
            0.25,
            EffectReeval::Visibility,
        ),
        create_hud_text(
            everyone(),
            null(),
            null(),
            &g.avg0,
            HudPosition::Top,
            1,
            null(),
            null(),
            color(Color::Orange),
            HudReeval::Visibility,
            SpecVisibility::Default,
        ),
    ]
}

/// An invisible HUD line that spaces the team lists apart.
fn spacer(sort_order: Value) -> Action {
    create_hud_text(
        everyone(),
        null(),
        custom_string("•", []),
        null(),
        HudPosition::Left,
        sort_order,
        null(),
        custom_color(0, 0, 0, 0),
        null(),
        HudReeval::Visibility,
        SpecVisibility::Always,
    )
}

fn by_team(g: &SpawnPointsGlobals) -> Vec<Action> {
    let team1_count = || count_of(&g.array_points_team1);
    let team2_count = || count_of(&g.array_points_team2);
    let mut actions = vec![
        set_global_variable(&g.n1, count_of(spawn_points(Team::One))),
        set_global_variable(&g.n2, count_of(spawn_points(Team::Two))),
        points(
            &g.i,
            Points {
                array: &g.array_points_team1,
                avg: &g.avg1,
                count: &g.n1,
                team: Team::One,
                label: label(&g.i, &g.array_points_team1, true),
                sort_order: g.i.get(),
                shade: opaque(ramp(80, 90, &g.i, &g.n1), ramp(160, 90, &g.i, &g.n1), 255),
                sphere: Color::SkyBlue,
                text_drop: 0.75,
            },
        )
        .commented("Team 1"),
        spacer(team1_count()),
        points(
            &g.i,
            Points {
                array: &g.array_points_team2,
                avg: &g.avg2,
                count: &g.n2,
                team: Team::Two,
                label: label(&g.i, &g.array_points_team2, true),
                sort_order: g.i.get() + team1_count(),
                shade: opaque(255, ramp(90, 90, &g.i, &g.n2), ramp(110, 90, &g.i, &g.n2)),
                sphere: Color::Red,
                text_drop: 1.0,
            },
        )
        .commented("Team 2"),
        spacer(team1_count() + team2_count()),
        modify_global_variable(&g.avg1, ModifyOp::Divide, &g.n1),
        modify_global_variable(&g.avg2, ModifyOp::Divide, &g.n2),
        set_global_variable(
            &g.obj_pos,
            if_then_else(
                mode_is(Gamemode::Push),
                payload_position(),
                objective_position(objective_index()),
            ),
        ),
        wait(0.064, Wait::IgnoreCondition),
    ];
    actions.extend(summary(g));
    actions
}

/// The objective, both team averages and their distances to the objective.
fn summary(g: &SpawnPointsGlobals) -> Vec<Action> {
    let grey = || opaque(200, 200, 200);
    let blue = || opaque(110, 190, 255);
    let pink = || opaque(255, 120, 140);
    let marker = |at: &Global, reeval, shade| {
        create_in_world_text(
            everyone(),
            custom_string("•", []),
            at,
            4,
            Clip::None,
            reeval,
            shade,
            SpecVisibility::Always,
        )
    };
    let distance = |team: u8, avg: &Global, sort_order: i32, shade| {
        create_hud_text(
            everyone(),
            null(),
            null(),
            custom_string(
                format!("Team {team} Distance to Objective: {{0}}"),
                [distance_between(avg, &g.obj_pos)],
            ),
            HudPosition::Right,
            sort_order,
            null(),
            null(),
            shade,
            HudReeval::Visibility,
            SpecVisibility::Never,
        )
    };
    vec![
        create_hud_text(
            everyone(),
            null(),
            null(),
            custom_string("[C] {0}", [g.obj_pos.get()]),
            HudPosition::Left,
            999,
            null(),
            null(),
            grey(),
            HudReeval::Visibility,
            SpecVisibility::Always,
        ),
        marker(&g.obj_pos, WorldTextReeval::VisibilityAndPosition, grey()),
        marker(&g.avg1, WorldTextReeval::Visibility, blue()),
        marker(&g.avg2, WorldTextReeval::Visibility, pink()),
        distance(1, &g.avg1, -2, blue()),
        distance(2, &g.avg2, -1, pink()),
    ]
}

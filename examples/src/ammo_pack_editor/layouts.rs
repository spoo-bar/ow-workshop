//! The hand-placed pack layouts and the rule that loads the chosen one.

use ow_workshop::actions::{for_global_variable, set_global_variable, wait};
use ow_workshop::data::{Map, Wait};
use ow_workshop::values::{and, array, count_of, current_map, map, or, value_in_array, vector};
use ow_workshop::{BasicRule, CompareOp, Condition, Event, Rule, Value};

use super::AmmoPackEditorGlobals;
use super::packs::create_pack_and_mirror;

const HANAOKA: [[f64; 3]; 16] = [
    [11.9, 39.5, 7.0],
    [-17.28, 41.5, 7.0],
    [-24.22, 44.03, -113.99],
    [11.06, 40.01, -104.28],
    [-26.94, 43.05, -51.49],
    [22.25, 41.0, -71.35],
    [-2.01, 41.5, -9.38],
    [-4.9, 39.82, -95.17],
    [-5.06, 38.34, -58.71],
    [-30.02, 44.02, -74.56],
    [-30.47, 40.0, -83.98],
    [15.6, 42.5, -12.81],
    [-23.58, 40.5, -17.33],
    [-5.05, 40.02, -33.72],
    [23.25, 44.5, 5.35],
    [16.81, 40.07, -38.3],
];

const HOLLYWOOD: [[f64; 3]; 30] = [
    [-17.7, 1.75, -15.6],
    [-11.21, 5.01, 41.79],
    [-18.52, 0.01, 42.49],
    [9.12, 1.75, 19.79],
    [11.36, 0.0, 44.4],
    [-5.78, 1.75, 10.88],
    [-38.79, 5.75, 25.16],
    [-34.78, -0.25, 10.32],
    [-39.51, 1.75, -3.29],
    [36.36, 2.75, -53.16],
    [6.76, 1.75, -9.74],
    [0.3, 1.75, -32.59],
    [3.01, 2.99, -59.37],
    [32.05, 1.86, -76.07],
    [-15.41, 1.73, -62.94],
    [16.61, 1.75, -40.02],
    [2.0, 10.75, -28.86],
    [2.06, 13.0, -66.18],
    [26.04, 1.62, -93.79],
    [-15.65, 1.75, -111.67],
    [6.84, 3.75, -97.19],
    [-35.29, 1.75, -84.66],
    [-44.35, 9.75, -106.46],
    [-19.0, 9.75, -116.3],
    [-40.0, 1.75, -103.29],
    [-26.72, 1.75, -123.88],
    [-44.03, 3.75, -137.79],
    [-18.34, 3.75, -153.27],
    [-12.56, 4.12, -88.43],
    [8.7, 3.75, -125.33],
];

const WORKSHOP_ISLAND: [[f64; 3]; 4] = [
    [8.0, 0.0, 8.0],
    [-8.0, 0.0, 8.0],
    [8.0, 0.0, -8.0],
    [-8.0, 0.0, -8.0],
];

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(manual(g)),
        Box::new(hanaoka(g)),
        Box::new(hollywood(g)),
        Box::new(workshop_island(g)),
        Box::new(load(g)),
    ]
}

fn positions(points: &[[f64; 3]]) -> Value {
    array(points.iter().map(|&[x, y, z]| vector(x, y, z)))
}

/// A rule that picks `points` as the packs to load.
fn layout(
    g: &AmmoPackEditorGlobals,
    name: &str,
    conditions: Vec<Condition>,
    points: &[[f64; 3]],
) -> BasicRule {
    BasicRule {
        conditions,
        actions: vec![set_global_variable(&g.initial_packs, positions(points))],
        ..BasicRule::new(format!("AMMO PACKS: {name}"), Event::OngoingGlobal)
    }
}

fn on_map(name: Map) -> Value {
    current_map().equals(map(name))
}

fn manual(g: &AmmoPackEditorGlobals) -> BasicRule {
    let mut rule = layout(g, "MANUAL LOAD", Vec::new(), &[[0.0, 0.0, 0.0]]);
    rule.enabled = false;
    rule.actions[0] = rule.actions[0].clone().commented(
        "load in custom vectors, optionally with a position and normal for mirroring.\nuseful for editing control stages individually.",
    );
    rule.actions.extend([
        set_global_variable(&g.p, vector(0, 0, 0)),
        set_global_variable(&g.n, vector(0, 0, 0)),
    ]);
    rule
}

fn hanaoka(g: &AmmoPackEditorGlobals) -> BasicRule {
    let condition = current_map().is(CompareOp::Eq, map(Map::Hanaoka));
    let mut rule = layout(g, "Hanaoka", vec![condition], &HANAOKA);
    rule.enabled = false;
    rule.actions.extend([
        set_global_variable(&g.p, vector(0, 39.5, 7)),
        set_global_variable(&g.n, vector(0, 0, 1)),
    ]);
    rule
}

fn hollywood(g: &AmmoPackEditorGlobals) -> BasicRule {
    let condition = or(on_map(Map::Hollywood), on_map(Map::HollywoodHalloween)).is_true();
    BasicRule {
        enabled: false,
        ..layout(g, "Hollywood", vec![condition], &HOLLYWOOD)
    }
}

fn workshop_island(g: &AmmoPackEditorGlobals) -> BasicRule {
    let condition = current_map().is(CompareOp::Eq, map(Map::WorkshopIsland));
    layout(g, "Workshop Island", vec![condition], &WORKSHOP_ISLAND)
}

fn load(g: &AmmoPackEditorGlobals) -> BasicRule {
    let mut body = vec![set_global_variable(
        &g.v,
        value_in_array(&g.initial_packs, &g.i),
    )];
    body.extend(create_pack_and_mirror(g));
    body.push(wait(0.016, Wait::IgnoreCondition));
    BasicRule {
        conditions: vec![g.initial_packs.get().is_true()],
        actions: vec![
            wait(3, Wait::IgnoreCondition),
            set_global_variable(&g.is_mirror_mode, and(&g.p, &g.n))
                .commented("if p and n were defined, start in mirror mode."),
            for_global_variable(&g.i, 0, count_of(&g.initial_packs), 1, body),
        ],
        ..BasicRule::new("Load Ammo Pack Positions", Event::OngoingGlobal)
    }
}

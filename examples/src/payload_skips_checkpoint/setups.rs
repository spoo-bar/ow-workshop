//! The setup positions for every supported map, one rule per map, built from
//! one table.

use ow_workshop::actions::{set_global_variable, set_global_variable_at_index, wait};
use ow_workshop::data::{Map, Wait};
use ow_workshop::values::{count_of, custom_string, map, or, vector};
use ow_workshop::{BasicRule, CompareOp, Condition, Event, Rule};

use super::PayloadSkipsCheckpointGlobals;

/// A named spot to stand at, with the direction to face, as `(x, y, z)`.
type Spot = (&'static str, [f64; 3], [f64; 3]);

/// The maps a setup rule fires on, and its spots.
struct Setup {
    /// The rule name, `SETUP: <name>`.
    name: &'static str,
    /// The map, followed by its seasonal variants.
    maps: &'static [Map],
    spots: &'static [Spot],
}

#[expect(
    clippy::approx_constant,
    reason = "a map coordinate that happens to be close to π"
)]
const SETUPS: &[Setup] = &[
    Setup {
        name: "Circuit Royal",
        maps: &[Map::CircuitRoyal],
        spots: &[
            ("Checkpoint A", [3.21, 5.82, -3.01], [0.48, 0.0, -0.88]),
            ("Checkpoint B", [48.51, 15.01, -8.21], [0.78, -0.01, -0.63]),
        ],
    },
    Setup {
        name: "Dorado",
        maps: &[Map::Dorado],
        spots: &[
            ("Checkpoint A", [66.58, 6.63, -15.21], [0.89, 0.0, 0.41]),
            ("Checkpoint B", [122.6, 10.83, 24.1], [0.97, 0.0, 0.24]),
            ("Gate B Open", [139.12, 11.0, 28.22], [0.97, 0.0, 0.24]),
        ],
    },
    Setup {
        name: "Havana",
        maps: &[Map::Havana],
        spots: &[
            ("Checkpoint A", [-17.81, 5.85, -79.27], [1.0, 0.0, 0.0]),
            ("Checkpoint B", [52.49, 5.82, -83.25], [1.0, 0.0, 0.0]),
        ],
    },
    Setup {
        name: "Junkertown",
        maps: &[Map::Junkertown],
        spots: &[
            ("Checkpoint A", [-29.23, 4.43, -47.28], [-0.5, 0.0, -0.86]),
            ("Gate A Close", [-35.27, 4.69, -63.31], [-0.81, 0.0, -0.58]),
            ("Checkpoint B", [-56.4, 7.26, -96.93], [-0.2, 0.0, -0.98]),
            ("Gate B Close", [-56.25, 7.51, -113.07], [-0.48, 0.0, -0.87]),
        ],
    },
    Setup {
        name: "Rialto",
        maps: &[Map::Rialto],
        spots: &[
            ("Checkpoint A", [45.77, -0.4, -69.0], [-1.0, 0.0, 0.0]),
            ("Checkpoint B", [-20.33, -1.4, -67.17], [-1.0, 0.0, 0.0]),
        ],
    },
    Setup {
        name: "Route 66",
        maps: &[Map::Route66],
        spots: &[
            ("Checkpoint A", [18.41, 2.09, -1.01], [-0.59, -0.03, -0.8]),
            ("Checkpoint B", [-48.74, 3.31, -14.36], [-0.51, 0.0, 0.86]),
        ],
    },
    Setup {
        name: "Shambali Monastery",
        maps: &[Map::ShambaliMonastery],
        spots: &[
            ("Checkpoint A", [-28.21, 14.76, 80.82], [1.0, 0.0, 0.06]),
            ("Checkpoint B", [-9.74, 24.88, 116.42], [-0.01, 0.0, 1.0]),
        ],
    },
    Setup {
        name: "Watchpoint: Gibraltar",
        maps: &[Map::WatchpointGibraltar],
        spots: &[
            ("Checkpoint A", [19.97, -5.16, -78.48], [0.69, 0.03, 0.72]),
            ("Gate A Close", [28.98, -5.16, -65.98], [0.99, -0.04, 0.1]),
            ("Checkpoint B", [65.58, -3.14, -33.22], [0.7, 0.0, 0.71]),
        ],
    },
    Setup {
        // The soft hyphen is in the reference rule name and is kept as is.
        name: "B\u{AD}lizzard World",
        maps: &[Map::BlizzWorld, Map::BlizzWorldWinter],
        spots: &[("Checkpoint", [-59.3, -0.4, 103.99], [0.63, 0.0, 0.77])],
    },
    Setup {
        name: "Eichenwalde",
        maps: &[Map::Eichenwalde, Map::EichenwaldeHalloween],
        spots: &[
            ("Gate Open", [20.97, 4.83, -58.32], [0.96, 0.0, -0.27]),
            ("Checkpoint", [86.15, 12.66, -74.93], [0.25, 0.0, 0.97]),
        ],
    },
    Setup {
        name: "Hollywood",
        maps: &[Map::Hollywood, Map::HollywoodHalloween],
        spots: &[("Checkpoint", [5.24, 1.85, -69.5], [-0.47, 0.0, -0.88])],
    },
    Setup {
        name: "King's Row",
        maps: &[Map::KingsRow, Map::KingsRowWinter],
        spots: &[("Checkpoint", [-93.11, 0.93, -9.77], [-0.98, 0.0, 0.17])],
    },
    Setup {
        name: "Midtown",
        maps: &[Map::Midtown],
        spots: &[("Checkpoint", [56.11, 3.58, -22.06], [1.0, 0.0, 0.0])],
    },
    Setup {
        name: "Numbani",
        maps: &[Map::Numbani],
        spots: &[("Checkpoint", [147.68, -4.17, 15.74], [0.58, 0.0, -0.81])],
    },
    Setup {
        name: "Paraiso",
        maps: &[Map::Paraiso],
        spots: &[("Checkpoint", [2.4, 4.83, -94.28], [0.88, 0.0, 0.47])],
    },
];

pub fn rules(g: &PayloadSkipsCheckpointGlobals) -> Vec<Box<dyn Rule + '_>> {
    let mut rules: Vec<Box<dyn Rule>> = SETUPS
        .iter()
        .map(|setup| Box::new(setup_rule(g, setup)) as Box<dyn Rule>)
        .collect();
    rules.push(Box::new(store_count(g)));
    rules
}

/// `map == Map(..)`, or an `Or` of comparisons when the map has variants.
fn on_map(g: &PayloadSkipsCheckpointGlobals, maps: &[Map]) -> Condition {
    match maps {
        [only] => g.map.get().is(CompareOp::Eq, map(*only)),
        [first, rest @ ..] => rest
            .iter()
            .fold(g.map.get().equals(map(*first)), |any, m| {
                or(any, g.map.get().equals(map(*m)))
            })
            .is_true(),
        [] => unreachable!("every setup names a map"),
    }
}

fn setup_rule(g: &PayloadSkipsCheckpointGlobals, setup: &Setup) -> BasicRule {
    let mut actions = Vec::new();
    for (index, (name, [x, y, z], [rx, ry, rz])) in (0..).zip(setup.spots) {
        actions.push(set_global_variable_at_index(
            &g.setup_name,
            index,
            custom_string(*name, []),
        ));
        actions.push(set_global_variable_at_index(
            &g.setup_pos,
            index,
            vector(*x, *y, *z),
        ));
        actions.push(set_global_variable_at_index(
            &g.setup_rot,
            index,
            vector(*rx, *ry, *rz),
        ));
    }
    BasicRule {
        conditions: vec![on_map(g, setup.maps)],
        actions,
        ..BasicRule::new(format!("SETUP: {}", setup.name), Event::OngoingGlobal)
    }
}

fn store_count(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    BasicRule {
        actions: vec![
            wait(0.016, Wait::IgnoreCondition),
            set_global_variable(&g.setup_count, count_of(&g.setup_name)),
        ],
        ..BasicRule::new("SETUP: STORE COUNT", Event::OngoingGlobal)
    }
}

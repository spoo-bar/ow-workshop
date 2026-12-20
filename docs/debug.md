# Debug display

In a debug build (`cargo build`), a mod can show what it is doing on the Overwatch HUD. Each rule, subroutine, global variable and player variable chooses whether and how it is shown. Release builds (`cargo build --release`) contain none of it.

## Attribute

```rust
#[debug(label = "Coins", hud = Left, sort_order = 3, color = Yellow, log_to_inspector)]
```

| Key | Meaning | Default |
|---|---|---|
| `label` | Text shown before the value | The item's name |
| `hud` | `Left`, `Top` or `Right` | `Left` |
| `sort_order` | Position among HUD lines at the same location | `0` |
| `color` | Any workshop colour, such as `Yellow` or `SkyBlue` | `White` |
| `log_to_inspector` | Rules and subroutines only: write a `Log To Inspector` line on each run | off |

`#[debug]` with no keys turns the display on with the defaults. Without the attribute an item has no debug display.

## Rules and subroutines

```rust
#[derive(WorkshopDebug)]
#[debug(label = "Starting coins", hud = Right, log_to_inspector)]
struct GiveStartingCoins {
    coins: PlayerVar,
}
```

Each annotated rule or subroutine gets a HUD line, `Starting coins: 3 runs, last at 12.5s`. A rule with several events shares one counter. Disabled rules are not instrumented. `BasicRule` and `BasicSubroutine` take the same options in their `debug` field.

## Variables

```rust
#[derive(Globals)]
struct MyGlobals {
    #[debug(label = "Wave", hud = Top, color = Yellow)]
    wave: Global,
}

#[derive(Players)]
struct MyPlayers {
    #[debug(sort_order = 1)]
    coins: PlayerVar,
}
```

A global variable is shown to everyone. A player variable is shown to each player with their own value.

## Generated script

The debug helpers are extra rules appended after the mod's own: `Debug: global variables`, `Debug: player variables` and `Debug: rules`. The run counters live in two global variables, `__debugRuns__` and `__debugLastRun__`, placed in the highest free indices so they never collide with the mod's variables. A debug build fails if fewer than two global slots are free.

## In game

<!-- Screenshot placeholder: replace with a capture of the debug HUD once verified in game. -->
![Debug HUD in game](images/debug-hud.png)

*Screenshot pending in-game verification.*

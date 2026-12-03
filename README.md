# Tank Rust

[![CI](https://github.com/muritane/tank-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/muritane/tank-rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An independent, original-asset, Battle City–style remake prototype inspired by Tank 2000: Ultimatum. No original executable, maps, sprites, sounds or code are included.

## Run

Install stable Rust from https://rustup.rs/. On Windows, use the MSVC toolchain and Visual Studio C++ Build Tools. On Debian/Ubuntu install `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`. Native file dialogs use rfd; Linux requires a running desktop with an XDG desktop portal and a file chooser backend.

    cargo run --release

## Campaign

The main menu offers Continue, New Game (two bundled sequential missions), Open Campaign File, Load Saved Game, Settings, Map Editor and Exit. Continue resumes the in-memory campaign or opens a saved game if none is loaded. Battles and restored saves start paused. New Game replaces the current session; save it first if needed.

A campaign manifest is JSON, for example [maps/campaign.json](maps/campaign.json). Its `levels` are ordered map filenames relative to the manifest directory. The save file is a versioned JSON snapshot containing the current mission, embedded campaign levels, destructible terrain state, active tanks and armor, shells, spawn and reload timers, lives, credits, AI mode and exploration history, plus speed and overlay preference. Continue from a saved file even if the original map files move. The save is written only on request, not automatically. Failed missions can be saved too; start a new game to restart the campaign.

## Economy

Start with the free Standard tank. Enemy bounties are credited immediately; victory adds the mission bonus. Open the garage during a battle (simulation pauses) to buy a replacement vehicle. There is only one active tank: replacing or destroying it loses the previous vehicle, with no resale. On death, the next tank is Standard for free, or buy a replacement before or after respawn if affordable. Lives are per mission; credits and the surviving selected tank type carry to the next mission, with full armor. Practice games never change the campaign bank or progress.

## Controls

| Key | Action |
|---|---|
| WASD / arrows | Move or turn |
| Space | Fire |
| P | Play/pause |
| F3 | Garage (in battle) |
| F4 | Settings (in battle) |
| Esc | Back / pause |
| F5 | Playtest (editor) |
| F6 | Save map (editor) |
| F7 | Open map (editor) |
| F8 | Mission setup (editor) |
| 1–8 | Select tile (editor) |
| Left/right mouse | Paint/erase (editor) |

Use the time slider (0.25x–3x) to change simulation speed; the simulation still runs at fixed 120 Hz ticks. Settings offers HQ assault, Explore / sweep (prefers less-visited terrain anchors), and Hunt player (local pursuit heuristic). The optional overlay shows visited anchors and current movement targets. These are simple experimental AI strategies, not perfect coverage or full pursuit pathfinding.

Tank classes have individual projectile speeds, damage, reload, armor and movement speeds.

## Map workshop

F6 and F7 open actual native OS file dialogs. Mission setup provides a tank-type dropdown, count stepper, append/remove/clear roster controls and victory bonus stepper. Playtest starts a separate practice game. Saving incomplete maps is allowed; playtesting requires validation.

The battlefield has 40×30 terrain cells (18 pixels each), 32×32 pixel tank hulls and one-pixel integer movement. HQ and spawn anchors occupy a 2×2 terrain footprint (36×36 pixels); the editor clears the footprint when placing objects. Spawn footprints are displayed in play mode. HQ is solid throughout its footprint and destroyed by a hit anywhere inside it.

## Map format v3

Plain UTF-8/ASCII; three header lines followed by exactly 30 rows of 40 terrain characters.

```text
TANK-RUST 3
enemies=standard:4,scout:3,heavy:2,standard:2,assault:1
bonus=200
```

See [maps/01.map](maps/01.map) for a complete map. Enemy groups spawn in order, at most four concurrently. Roster count is 1–100. The previous v2 map format is accepted, with the HQ moved inward if necessary and its footprint cleared. Verify converted maps before playtesting. The old 26×20 v1 format is not supported.

| Tile | Meaning |
|---|---|
| `.` | Ground |
| `#` | Brick |
| `X` | Steel |
| `~` | Water |
| `+` | Forest |
| `B` | HQ anchor |
| `P` | Player spawn anchor |
| `E` | Enemy spawn anchor |

## Development

- `src/campaign.rs`: campaign progression and versioned save snapshots.
- `src/map.rs`: terrain, map file format, full-hull collision and navigation.
- `src/tank.rs`: shared tank catalog.
- `src/game.rs`: fixed-step simulation, combat, AI, economy.
- `src/main.rs`: renderer, menu, settings, editor, garage, native file dialogs.

Run `cargo fmt --all`, `cargo clippy --all-targets`, `cargo test --all-targets`, and `cargo build --release`. CI builds on Windows and Linux. Rustfmt is initially advisory. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT for original contributions. Third-party dependencies retain their own licenses. This is an unofficial fan-inspired project.

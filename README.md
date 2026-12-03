# Tank Rust

[![CI](https://github.com/muritane/tank-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/muritane/tank-rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An independent, original-asset, Battle City–style remake prototype inspired by Tank 2000: Ultimatum. No original executable, maps, sprites, sounds or code are included.

## Run

Install stable Rust from https://rustup.rs/. On Windows, use the MSVC toolchain and Visual Studio C++ Build Tools. On Debian/Ubuntu install `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.

    cargo run --release

## Controls

| Key | Action |
|---|---|
| WASD / arrows | Move or turn, independently of the terrain grid |
| Space | Fire |
| F2 / Esc | Editor |
| F3 | Garage (in editor or after a mission) |
| F5 | Playtest / restart |
| F6 | Save as (editor) |
| F7 | Open file (editor) |
| F8 | Edit ordered enemy roster (editor) |
| F9 | Edit victory bonus (editor) |
| 1–8 | Select tile (editor) |
| Left/right mouse | Paint/erase (editor) |

The battlefield has 40×30 terrain cells (18 pixels each), with 32×32 pixel tank hulls and one-pixel integer movement at a fixed 120 Hz. The player's tank can stop or turn immediately. Enemy navigation uses small-cell anchors and respects hull width. Bricks are destructible, steel blocks shots, water blocks tanks, and forest partially obscures vehicles. Tanks have different armor, speed, damage and reload times.

## Garage / credits

The free Standard tank is always available. Win a mission to bank its enemy bounties and victory bonus. Buy other tanks once per session, then select an owned vehicle in the garage. Loss or abandonment earns no bank credits. Repeat missions and editor-created maps are intentionally eligible for rewards in this sandbox prototype. The bank and ownership reset on exit; campaign progression and persistence are not yet implemented.

## Map workshop

F6 and F7 open in-game path dialogs. Enter a relative or absolute path (including spaces); no filename is mandatory. Relative paths resolve from the working directory. Ctrl+A clears the field; Backspace edits; Enter confirms; Escape cancels. Saving overwrites an existing file at the chosen path. The most recent path is remembered during the session. The embedded first level can always be restored. There is no native OS file picker yet.

F8 changes the enemy sequence (tank:count groups); F9 changes the win bonus. The editor allows incomplete maps to be saved, but playtesting requires one HQ, one player, one or more enemy spawn anchors, and traversable tank-width routes. Spawn anchors need clear 2×2 footprints to their right and below. Playtesting does not mutate the editor map.

## Map format v2

Plain UTF-8/ASCII; three header lines followed by exactly 30 rows of 40 terrain characters.

```text
TANK-RUST 2
enemies=standard:4,scout:3,heavy:2,standard:2,assault:1
bonus=200
```

The example is just the header. See [maps/01.map](maps/01.map) for a complete level. Enemy groups spawn in the listed order, with up to four concurrent enemies. Roster count is 1–100. The previous 26×20 format is rejected explicitly instead of silently resizing or corrupting maps; conversion is not yet implemented.

| Tile | Meaning |
|---|---|
| `.` | Ground |
| `#` | Brick |
| `X` | Steel |
| `~` | Water |
| `+` | Forest |
| `B` | HQ |
| `P` | Player spawn anchor |
| `E` | Enemy spawn anchor |

## Development

- `src/map.rs`: terrain, map file format, full-hull collision, footprint validation and navigation.
- `src/tank.rs`: shared tank catalog and garage.
- `src/game.rs`: fixed-step simulation, combat, AI, reward settlement.
- `src/main.rs`: Macroquad renderer, game UI, workshop and garage.

Run `cargo fmt --all`, `cargo clippy --all-targets`, `cargo test --all-targets`, and `cargo build --release`. CI builds on Windows and Linux. Rustfmt is initially advisory. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT for original contributions. Third-party dependencies retain their own licenses. This is an unofficial fan-inspired project.

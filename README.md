# Tank Rust

[![CI](https://github.com/muritane/tank-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/muritane/tank-rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An independent, original-asset, Battle City–style remake prototype inspired by Tank 2000: Ultimatum. It is not a port of the original executable, and does not include original maps, sprites, sounds or code.

## Run (Windows or Linux)

Install stable Rust from https://rustup.rs/. On Windows, use the MSVC toolchain and Visual Studio C++ Build Tools. On Debian/Ubuntu, install the native libraries:

    sudo apt-get install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev

Clone and run:

    git clone https://github.com/muritane/tank-rust.git
    cd tank-rust
    cargo run --release

The first build downloads Macroquad and its dependencies. The release executable is under `target/release/` (with .exe on Windows). Run from the project directory if you want the editor's `maps/custom.map` to live in this project.

## Game

- Arrow keys or WASD: move (tile-aligned, continuous motion between tiles).
- Space: fire; hold for repeated fire.
- F2 or Esc: open editor.
- F5: restart / playtest current editor map.
- Destroy all 12 enemies, protect the HQ and survive with three lives.
- Bricks are destructible, steel stops shells, water blocks tanks but not shells, forests obscure tanks. Both sides can destroy the HQ. Opposing shells cancel each other.
- Enemies use a grid distance field to approach the HQ, can shoot through brick obstacles, and avoid occupied tiles. Up to four enemies are active at once.

## Map workshop

Press F2 in the game to open the editor. Select tile with keys 1–8 or click the palette. Left-click/drag paints, right-click/drag erases. Base and player markers are unique, while enemy markers can be repeated. Playtest with F5. Gameplay takes a copy of the editor map, so destruction never modifies your editor layout.

F6 saves to `maps/custom.map`; F7 loads that file. Reset restores the bundled map (does not overwrite the saved file). Saving can preserve unfinished layouts; playtesting requires validation.

## Map format

Plain UTF-8/ASCII, exactly 26 columns × 20 rows, one character per cell. Map 01 is in `maps/01.map` and embedded in the binary.

| Character | Meaning |
|---|---|
| `.` | Open ground |
| `#` | Brick |
| `X` | Steel |
| `~` | Water |
| `+` | Forest |
| `B` | Headquarters |
| `P` | Player spawn |
| `E` | Enemy spawn |

A valid map requires exactly one player and HQ, at least one enemy spawn, and connected routes (bricks count as destructible).

## Architecture

- `src/map.rs`: shared tile model, serialization, validation and grid utilities.
- `src/game.rs`: simulation, movement reservations, enemies, bullets, respawn and mission rules. Fixed 120 Hz update.
- `src/main.rs`: Macroquad window, original procedural graphics, input, editor and HUD.
- `maps/01.map`: original first level.

## Development

    cargo fmt
    cargo clippy --all-targets
    cargo test
    cargo build --release

See [CONTRIBUTING.md](CONTRIBUTING.md). CI checks Windows and Linux. Formatting is initially advisory until the source can be formatted with rustfmt. Commit the generated Cargo.lock after the first successful dependency resolution; it is not ignored.

## Status

Early prototype. The original source was created without access to a Rust toolchain, so compilation and graphical playtesting have not been verified locally. See Actions for build/test status. No audio, original-game asset import, network play, power-ups, campaign, or full fidelity to Tank 2000: Ultimatum is claimed. Map size and save filename are fixed.

## License

MIT for this repository's original contributions; see [LICENSE](LICENSE). Third-party dependencies retain their own licenses. The original games' names, code, graphics and sounds are not licensed by this project. This is an unofficial fan-inspired project.

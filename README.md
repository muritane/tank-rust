# Tank Rust

[![CI](https://github.com/muritane/tank-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/muritane/tank-rust/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An independent, original-asset, Battle City–style remake prototype inspired by Tank 2000: Ultimatum. No original executable, maps, sprites, sounds or code are included.

## Run

Install stable Rust from https://rustup.rs/. On Windows, use the MSVC toolchain and Visual Studio C++ Build Tools. On Debian/Ubuntu install `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev libwayland-dev pkg-config`. Native file dialogs use rfd; Linux requires a running desktop with an XDG desktop portal and a file chooser backend.

    cargo run --release

## Visuals (v0.6)

The original graphical style is a target, but the supplied [video](https://www.youtube.com/watch?v=iLO0OyuYhis) and archived screenshots could not be retrieved in the authoring environment. This is original retro artwork, not a reconstruction of verified individual pixels. See [visual design notes](docs/VISUALS.md).

The new renderer uses one generated nearest-filtered sprite atlas with 32×32 source artwork: four vehicle silhouettes, two team palettes, three animated tread frames, wall damage stages, steel, foliage, water frames and a command bunker. All sprite art is generated from Rust code and needs no external files. Forest canopy overlays vehicles. Shells, flashes, hit sparks, explosions, spawn and transformation effects use the existing fixed-step timing. Garage cards show the same tank graphics as the battlefield and pickups. The HUD shows shell type and reload readiness; ammunition is still unlimited (no gameplay balance change). The current campaign/map format and all simulation rules remain unchanged. Temporary particle effects are not saved; track/muzzle animation state has backward-compatible defaults.

## Campaign

The main menu offers Continue, New Game (two bundled sequential missions), Open Campaign File, Load Saved Game, Settings, Map Editor and Exit. Continue resumes the in-memory campaign or opens a saved game if none is loaded. Battles and restored saves start paused. New Game replaces the current session; save it first if needed.

A campaign manifest is JSON, for example [maps/campaign.json](maps/campaign.json). Its `levels` are ordered map filenames relative to the manifest directory. The save file is a versioned JSON snapshot containing the current mission, embedded campaign levels, destructible terrain state, active tanks and armor, shells, spawn and reload timers, lives, credits, AI mode and exploration history, plus speed and overlay preference. Continue from a saved file even if the original map files move. The save is written only on request, not automatically. Failed missions can be saved too; start a new game to restart the campaign.

## Economy

Start with the free Standard tank. Enemy bounties are credited immediately; victory adds the mission bonus. The garage is accessible only before the first simulation tick, after player destruction while a life remains, or after mission completion. On death the game pauses so the player can choose a paid replacement, or resume to deploy the free Standard tank. There is only one active player vehicle; no mid-battle purchases or resale. Mystery transformations are the only in-battle vehicle changes. A surviving tank type and credits carry to the next mission (full armor and three lives). Allied kills earn team credits; enemy self-inflicted kills count toward mission completion but earn no player credits. Practice games never change the campaign bank or progress.

## Team AI and fog of war

Settings offers three modes: HQ assault, Explore / sweep and Hunt player. Each team maintains its own shared terrain memory, last observed hostile contact (expires after ten seconds), and visited anchors. Tanks perceive terrain directionally (up to seven cells forward, three to the sides, one behind); brick, steel, HQ and forest occlude vision. Forest conceals tanks beyond close range. Water is visible through, but blocks movement. Unknown cells are optimistic candidates; physical contact reveals obstacles and shell impacts update the shooter's team knowledge. AI does not use the true map distance field to plan.

A frontier planner prioritizes unknown regions or remembered targets and avoids teammates' current hulls and reserved next positions. When blocked it learns terrain or backs off and replans. Shooting requires an observed aligned hostile, known enemy HQ or encountered brick. A conservative friendly firing-lane check is applied even with friendly damage disabled. Friendly tanks intercept shells in either mode; optional friendly damage affects tanks and the player's HQ. Shots already in flight can still hit a teammate crossing the firing lane.

Optional AI allies: choose Solo, 1 or 2 allied tanks in Settings. The choice applies to the next deployment before its first tick. Two allies plus the human can face up to three active enemy tanks, with the remaining enemy roster still spawning in waves. Allies share the same planner, protect their side, have finite lives (no automatic respawn), and earn team credits. This is not a symmetric deathmatch: the original HQ-defense objective remains.

The debug overlay can show either team's unknown terrain (dark), remembered cells (dim), recently observed cells (blue), remembered contact (orange), sensor directions (blue lines) and next movement targets (green). The Settings option **Fog tanks: Show all / Visible only** controls whether all tanks remain visible for debugging (default) or opposing tanks require a current directional line of sight from the selected team. The selected team’s own tanks always remain visible. Remembered contacts are still shown; the normal non-fog view is unchanged. The HQ is always drawn at its full size while intact, independently of AI discovery. Both overlay perspective and tank visibility preference are saved in campaign files; Fog/AI memory and team settings are persisted in campaign saves. v0.5 segmented-terrain saves are version 3; earlier live battle snapshots are explicitly rejected because the terrain geometry changed. The AI remains an experimental heuristic; it is not guaranteed to explore every cell or solve every traffic deadlock.

## Controls

| Key | Action |
|---|---|
| WASD / arrows | Move or turn |
| Space | Fire |
| P | Play/pause |
| F3 | Garage (deployment / death / mission completion) |
| F4 | Settings (in battle) |
| Esc | Back / pause |
| F5 | Playtest (editor) |
| F6 | Save map (editor) |
| F7 | Open map (editor) |
| F8 | Mission setup (editor) |
| 1–9 | Select tile (editor) |
| Tab | Cycle terrain shape: 3×1, 1×3, 3×3 |
| Left/right mouse | Paint/erase (editor) |

Use the time slider (0.25x–3x) to change simulation speed; the simulation still runs at fixed 120 Hz ticks. Settings offers team AI modes and an optional fog/vision overlay.

Tank classes have individual projectile speeds, damage, reload, armor and movement speeds. Wall demolition is an independent weapon attribute.

| Tank | Armor | Tank damage | Cannon |
|---|---:|---:|---|
| Standard | 2 | 1 | Ordinary |
| Scout | 1 | 1 | Ordinary |
| Heavy | 4 | 2 | Ordinary |
| Assault | 2 | 2 | Siege |

Ordinary and reinforced walls each have three visible damage stages: intact, damaged and critical. Each qualifying shell advances one stage per hit on the entire segment; the third destroys the entire segment. Multiple samples of a shell touching one segment do not inflict multiple hits. All cannons damage brick, only siege cannons damage reinforced walls, and solid steel is indestructible. An ordinary heavy tank can therefore protect the reinforced walls around the HQ, even though its armor and anti-tank damage are high. AI navigation respects remembered wall materials and its current cannon. Stage changes are remembered by the team that hit them.

## Mystery transformations

Each enemy destroyed by the player or an ally attempts to drop one mystery crate on a random free 3×3 area. When no suitable area is available, no crate is placed. Outcomes are independently uniform over the four tank types (25% each, including the current type). The rolled tank model is shown by default (miniature sprite and name); Settings → Pickups switches to the question-mark presentation. This is a human-facing option saved in campaign files. Any human or AI tank can pick up a crate by moving its center into it, immediately replacing the current vehicle with a fully armored random type without changing credits or lives. A downgrade is just as possible as an upgrade. AI may pursue crates in its own directional vision; its policy still does not use the outcome. Crates do not expire and are saved with the rolled result and random generator state. Mission completion still ends combat, and unused crates do not carry to the next mission.

## Map workshop

F6 and F7 open actual native OS file dialogs. Mission setup provides a tank-type dropdown, count stepper, append/remove/clear roster controls and victory bonus stepper. Playtest starts a separate practice game. Saving incomplete maps is allowed; playtesting requires validation.

The battlefield has 40×30 terrain cells (18 pixels each), 54×54 pixel tank hulls and one-pixel integer movement. HQ and spawn anchors occupy a 3×3 terrain footprint (54×54 pixels); the editor clears the footprint when placing objects. All walls, water and forest use 3×1, 1×3 or 3×3 terrain segments. The editor snaps terrain brushes to their selected shape and erases whole overlapping segments. Free ground and the underlying collision grid remain individual cells. A wall segment shares one material and damage state. Spawn footprints are displayed in play mode. HQ is solid throughout its footprint and destroyed by a hit anywhere inside it.

## Map format v5

Plain UTF-8/ASCII; four header lines followed by exactly 30 rows of 40 terrain characters.

```text
TANK-RUST 5
enemies=standard:4,scout:3,heavy:2,standard:2,assault:1
bonus=200
segments=3:5:S,19:5:V,19:26:H
```

See [maps/01.map](maps/01.map) for a complete map. Enemy groups spawn in order, at most four concurrently. Roster count is 1–100. The segment header uses zero-based x:y:shape coordinates (H = 3×1, V = 1×3, S = 3×3); every terrain cell belongs to exactly one segment with a uniform tile state. Previous v2/v3/v4 layouts can be opened: old anchors are enlarged as needed, and terrain is grouped into matching rectangles first, then extended into open ground if possible. Leftover fragments that cannot form a full segment are removed. Review migrated layouts, especially narrow passages; keep a copy of the original. Overlapping converted anchors are rejected. Structural validation assumes potentially destructible walls can be removed, not that every tank can remove them. The old 26×20 v1 format is not supported.

| Tile | Meaning |
|---|---|
| `.` | Ground |
| `#` / `1` / `2` | Brick: intact / damaged / critical |
| `R` / `r` / `3` | Reinforced: intact / damaged / critical |
| `X` | Indestructible steel |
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
- `src/ai.rs`: perception, shared knowledge and frontier routing.
- `src/main.rs`: renderer, menu, settings, editor, garage, native file dialogs.

Run `cargo fmt --all`, `cargo clippy --all-targets`, `cargo test --all-targets`, and `cargo build --release`. CI builds on Windows and Linux. Rustfmt is initially advisory. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT for original contributions. Third-party dependencies retain their own licenses. This is an unofficial fan-inspired project.

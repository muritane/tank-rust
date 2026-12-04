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

The three settings profiles (HQ assault, Explore / sweep and Hunt player) now bias a weighted tactical planner rather than disable other behaviors. Each AI tank considers locating or intercepting opponents, locating or attacking the HQ, allied HQ defense, useful transformations and patrol. Terrain discovery is a side effect of searching for objectives, never a separate coverage goal. Tank types add their own role biases: Scout = reconnaissance, Standard = fighter, Heavy = armored breaker/guard, Assault = siege/guard. Heavy cannot breach reinforced walls; Assault can. Global profiles still modify all roles, and transformations immediately change the role.

Each observed opponent has a stable battle ID, last seen center, estimated velocity and observation time. AI predicts its likely position for up to 1.5 seconds of motion, stops at remembered barriers, and decays confidence over ten seconds. These are hypotheses, never hidden ground truth. The enemy team also keeps up to three HQ hypotheses based on unobserved 3×3 footprints near remembered clusters of walls. Observed non-HQ cells eliminate candidates. Heavy/Assault can investigate credible suspected fortifications, including firing at a qualifying wall from nearby; the other roles prioritize reconnaissance or combat. Confirmed HQ observations supersede guesses and disable further HQ search. Strong hypotheses reduce the reward for generic HQ search. If the level has no HQ, no HQ hypotheses or HQ-search intentions are generated. Search candidates require a plausible 3×3 target footprint; isolated unknown cells surrounded by known obstacles have no search value. Mobile-target search uses last visual-check times rather than map coverage, so old known ground and concealed forest can become relevant again. A confident hostile contact suppresses general hostile search; with less reliable contact, search priority rises. Confirmed objectives, estimates and search candidates compete using route cost and role weights, favoring reachable nearby objectives over distant ones. It retains a multi-cell route and periodically reassesses it (about 0.6 simulation seconds, at an aligned waypoint). Motion carries its remaining pixel budget across waypoints. A blocked tank learns terrain, temporarily penalizes the failed destination, retreats and replans. Team update priority rotates; reservations avoid teammates' hulls and next destinations. These heuristics reduce but cannot eliminate deadlocks.

Directional vision extends to the map edge in front, with a widening forward cone, three-cell side sensing and one-cell rear sensing. Walls, forest and HQ occlude vision; water does not. Forest conceals tanks and is attractive as cover. Sensors update at 10 Hz. Each team retains explored terrain, its tracked hostiles, latest contact (expires after ten seconds), HQ hypotheses and visits. Route planning uses only that team's remembered terrain; unknown cells are optimistic candidates. Allies additionally know their own HQ location. Contact and shell hits reveal encountered terrain.

The weighted shortest-path search charges higher costs for breaking walls (including remaining wall strength). Water, solid steel and reinforced walls that the current cannon cannot breach are excluded. Allied AI avoids demolition near HQ and its shells cannot damage any segment within four Manhattan terrain cells of the HQ footprint, even if a hostile moves out of the way. The protected region is conservatively enlarged for route planning. Enemy AI may breach walls and attack remembered HQ positions when aligned. Direct combat, teammate firing safety and real collision checks still use physical geometry. Human shots retain the previous rules, including the friendly-fire option.

Optional AI allies: choose Solo, 1 or 2 allied tanks in Settings before deployment. Allies have finite lives; the enemy roster remains unchanged. Maps may omit HQ for elimination-only missions. The debug overlay displays team fog, recent contacts, clipped sight guides, multi-waypoint routes and role/intent labels, predicted hostile positions and HQ hypotheses. Normal non-fog rendering is unchanged. The intact HQ remains visible to the human independently of enemy discovery. The current campaign is asymmetric: player wins by clearing the enemy roster; enemies win by destroying the player's HQ (if present) or exhausting the player's lives. No opposing HQ is introduced. AI data and new route state are saved; existing version 3 saves load with default route fields.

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

Each enemy destroyed by the player or an ally attempts to drop one mystery crate on a random free 3×3 area. When no suitable area is available, no crate is placed. Outcomes are independently uniform over the four tank types (25% each, including the current type). The rolled tank model is shown by default (miniature sprite and name); Settings → Pickups switches to the question-mark presentation. This option also determines whether AI knows a visible pickup's result, and is saved in campaign files. Any human or AI tank can pick up a crate by moving its center into it, immediately replacing the current vehicle with a fully armored random type without changing credits or lives. The human can still collect any outcome. AI evaluates revealed pickups using remaining armor, mobility, weapon damage/reload, projectile speed and siege capability, declining nonpositive-value swaps. Hidden pickups are evaluated by average expected gain; accidental collection can still result in a downgrade. AI only pursues pickups within its own directional vision. Crates do not expire and are saved with the rolled result and random generator state. Mission completion still ends combat, and unused crates do not carry to the next mission.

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

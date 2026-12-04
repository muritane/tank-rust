# Changelog

## Unreleased / v0.7

- Replace generic terrain coverage with objective-specific searches for hostile tanks and HQ; reject impossible footprints, age visual checks independently of terrain memory, suppress searches for confident targets.
- Fix velocity-estimate floating point comparison reported by CI.

- Tank-specific recon/fighter/breaker/siege role weights; tracked opponent motion and confidence, inferred HQ candidates, targeted fortification investigation.
- Optional HQ for elimination-only maps; preserved asymmetric campaign victory rules.
- Role and belief debugging overlay, backward-compatible tracking IDs and save defaults.
- Fix inherited graphics Clippy warning.

- Cached multi-cell weighted routes, continuous pixel-budget movement, periodic tactical reassessment and temporary blocked-target avoidance.
- Full-depth forward vision; tactical profiles bias exploration, interception, HQ assault/guard, patrol and pickup choices.
- Material-aware demolition costs, allied HQ wall protection at firing and impact, cover-aware decisions.
- Revealed pickup utility evaluation and hidden pickup expected-value policy.
- Debug route and intent visualization; compatible version 3 saves.

## v0.6

- Original retro sprite atlas with distinct tank hulls/turrets, moving treads, animated water, textured terrain and damage states.
- Muzzle flash, directional shell graphics, impact sparks, explosions, smoke, spawn and transformation rings.
- Refined beveled UI, garage vehicle previews and ammunition/reload indicators.
- Cosmetics follow simulation ticks; no engine migration or gameplay balance changes.

## v0.5

- Terrain units are horizontal 3×1, vertical 1×3 or square 3×3 segments with atomic damage and erasing; map format v5.
- Reveal the replacement tank in pickups by default; optional hidden mode, persisted in saves.
- Fix Windows Clippy range-loop diagnostics and Linux Wayland CI dependencies.

- 3×3 tank, HQ, spawn and mystery crate footprints (54 pixels).
- Three damage stages for brick and reinforced walls; distinct ordinary and siege cannons.
- Random vehicle transformations available to both teams; uniform outcomes, persistent RNG and pickups.
- Updated maps, editor palette, garage and AI pathfinding; v4 level format with legacy map conversion.
- New battle save version (old 2×2 live snapshots are not compatible).

## v0.4

- Address reported Clippy diagnostics; group team AI inputs into a context struct.
- Optional line-of-sight-only opposing tank rendering in either fog perspective.
- Always render the intact HQ above fog without changing AI knowledge.
- Persist fog display preferences in campaign saves.

- Fix spawn-order count label and use AI display names directly.
- Restrict vehicle purchases to deployment, death and mission transitions.
- Team-shared directional vision, remembered terrain and contacts, frontier planning and collision feedback.
- Friendly damage toggle, firing-lane checks and teammate reservations.
- Optional allied AI tanks; team-specific fog/vision overlay.
- Backward-compatible campaign snapshots with AI memory and allies.

## v0.3

- Main menu, two-mission campaign and custom JSON campaign manifests.
- Full versioned game snapshots and native map/save/campaign file dialogs.
- Single active tank, immediate kill credits, paid replacement and free Standard respawn.
- Full-sized HQ and spawn markers, v3 map format with v2 migration.
- Three selectable enemy behaviors, exploration/target overlay.
- Per-class projectile speed, pause and 0.25–3x time slider.
- Dropdowns and steppers for mission setup and AI selection.

## v0.2

- Fine-grained integer tank movement and larger tanks.
- Version 2 map format, editable enemy roster, map file paths.
- Four tank classes and initial garage.
- Historical research in docs/FEATURES.md.

## Initial prototype

- Tile-based arcade engine, enemy AI, one original map and map editor.
- MIT license and cross-platform CI.

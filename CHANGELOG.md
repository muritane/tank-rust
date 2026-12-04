# Changelog

## Unreleased / v0.4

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

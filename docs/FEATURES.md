# Tank 2000 research and feature review

This is a proposal, not a reconstruction of verified original mechanics.

## Historical evidence

- [Мой компьютер, issue 37/208 (2002), review of Super Tanks 2000: Ultimatum 5.0](https://sector.biz.ua/mycomp/mid208/aid6.html): base defense, keyboard-controlled single-player and local two-player play, extensive configuration, replaceable graphics and audio, battle map editor, distinctive music and voice effects.
- [Old-Games.RU forum, 2006 review of Tank 2000: Ultimatum 4.2.22](https://www.old-games.ru/forum/threads/tanchiki-obzor.13077/): multiple tank types, kill target, base defense, two-player mode and map editor. Mentions later versions up to 7.0. Does not verify exact tank stats or shop prices.
- The user's recollection of larger tanks, fine movement and a purchase system informs our design. Exact original movement increments, garage rules, rewards and roster format are not independently verified. Do not copy original game assets.

## Proposed review checklist

- [ ] Tank-focused larger sprites, no grid in play mode, fine integer movement, partial brick destruction (first pass in this branch).
- [ ] Tank catalog: Standard, Scout, Heavy, Assault (provisional stats; implementation in this branch).
- [ ] Per-level ordered enemy roster, bounties and victory bonus (first pass in this branch).
- [ ] Free starting vehicle and session-only garage (first pass in this branch).
- [ ] Campaign progression: choose whether credits are banked on victory, on loss, or per kill; whether destroyed purchased tanks are permanently lost; whether replaying maps earns credits; whether shop availability varies by mission.
- [ ] Persistent save profile separate from editable map files; practice mode must not alter campaign progress.
- [ ] Larger or variable dimensions, map browser and native file picker; conversion from v1 maps.
- [ ] Enemy AI roles (rush, hunter, defender), wave timing, spawn rates and boss tanks.
- [ ] Local co-op, configurable keybindings, difficulty, and gamepad support.
- [ ] Power-ups (armor, repair, rapid fire, extra life, temporary invulnerability; proposed, not verified in Ultimatum).
- [ ] Original sprite packs, tracks, explosions, shell impacts, audio and music packs.
- [ ] Additional mission types beyond HQ defense, if desired.

Prioritize movement and combat feel before building a large campaign. Tune tank stats after hands-on testing.

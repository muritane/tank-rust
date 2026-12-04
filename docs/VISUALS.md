# Visual design and reference status

## References

- User-provided footage: https://www.youtube.com/watch?v=iLO0OyuYhis — video and thumbnail were inaccessible during this iteration. No frames could be inspected.
- [Tank 2000: Ultimatum archive listing](https://gamestracker.org/torrents/pc/simuljatory/tankultimatum_tank2000_ultimatum/10-1-0-34249) — lists four screenshots but individual image URLs were inaccessible. The listing identifies the title and Battle City inspiration.
- [Historical discussion of Tank 2000: Ultimatum 4.2.22](https://www.old-games.ru/forum/threads/tanchiki-obzor.13077/) — confirms distinct tank types, HQ defence and the level editor. It does not specify the exact sprite palette or animation frames.

The palette, shapes and animation designs in this branch are original approximations of a late-1990s/early-2000s 2D arcade look. No claims of exact reference fidelity, and no copied assets.

## Architecture

Keep Macroquad. There is no need to replace a working 2D fixed-step simulation. `src/gfx.rs` generates a padded atlas of 32×32 RGBA artwork once on the render thread; uses nearest sampling and rotates tank images in cardinal directions. The engine provides tread distance and muzzle-flash counters and temporary effect events. No cosmetic RNG shares state with the game. Existing geometry remains 54×54 hulls with 18px terrain cells and segmented walls.

## Visual language

Dark subtle ground; terracotta brick; blue-gray reinforced panels and beveled steel; blue moving water; green foliage; a gold-emblem concrete HQ. Standard/scout/heavy/assault have different track widths, hull silhouettes, turrets and barrel designs. Allies have a green marking, enemies red. Treads advance only as the vehicle moves; water and effects advance by simulation ticks. Ordinary and siege shells are visually distinct. A hit advances existing wall damage mechanics; it does not change hit counts.

## Review checklist

1. Readability of team colors and vehicle classes at 54px.
2. Legibility of intact/damaged/critical materials and the HQ under fog.
3. Directional shell appearance, track motion, impact and explosion timings at 0.25x and 3x.
4. Pickup thumbnails, garage cards, reload HUD and hidden pickup mode.
5. Native dialog and editor behavior unchanged; existing campaign saves load.

Future: compare against actual reference screenshots or extracted frames supplied by the user; tune palette, sprites, projectile appearance and effects accordingly. Consider original sound effects and music; no audio or new ammo resource mechanics are added here.

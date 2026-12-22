# ADR-0034: Living tactical combat, HUD, animation, camera and procedural arenas

Accepted on 2026-12-22 for Wave 32.

```decision
status: accepted
```

Extends [ADR-0011](ADR-0011-combat-forecasts-and-event-playback.md), [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md), [ADR-0026](ADR-0026-tactical-arenas-group-fights-elemental-ways-and-12-spell-kits.md) and [ADR-0031](ADR-0031-native-webgpu-backend-wgsl-and-webgl2-fallback.md). The evidence is in the [combat UX study](../design/ANKAMA_COMBAT_UX_TIMELINE_CAMERA_AND_ARENA_STUDY.md).

## Decision

Every fight answers four questions at a glance: whose turn, who is next, how hurt, what is on them. Every body reacts. The camera follows the action without taking control from the player. Each open-world fight gets its own fair arena.

1. The server stays the only authority. Motion, plates and camera are presentation, and no visual state is read by validation.
2. Body language is derived from accepted poses and burst ages. It holds no timers, so the next snapshot cannot cut a recoil or a fall.
3. Layout, easing, icons and text live in JS and CSS. Rust exports projected anchors and small commands.
4. Animation changes CPU matrices and bone palettes. WebGPU and WebGL2 read the same ones, so neither needs a shader variant.
5. Reduced motion removes shake, breathing and tweening. It never removes information.

## HUD

| Part | Rule |
|---|---|
| Turn order | One card per fighter in the frozen order, defeated last. Portrait, team stripe, HP bar, separate shield bar, order number, Next tag, up to three states |
| Card input | Hover highlights the fighter in the world. Click casts at it with an armed spell, or pins its card. Double-click centers the camera. An illegal target keeps the spell armed |
| Nameplates | Fixed screen size. HP, shield, exact forecast of the hovered cast, states with turn badges, facing, and affinity while a damaging spell is armed |
| Overlap | Near plates keep their place. A farther plate moves up 22 px, at most three times |
| Inspection | Works for both teams and during enemy turns. Intents stay blocked by the same `tile_intent` check |
| Placement | Pad and Ready counters, auto-place by order role, a swap with an unowned companion, and a Ready pulse |

Burned, Rooted and Poisoned show exact turns. Wet, Shocked and Weakened say that they end after the carrier's next turn. Guarded has no turn limit and shows no number.

## Turn clock

A fight with two or more human seats has a 45 second clock on the acting seat. It ends that turn through the existing `CombatEndTurn` path. An accepted action does not refill it. A reconnect does not refill it. Solo fights stay untimed, and the 20 second offline limit is unchanged.

The remaining time travels as `turn_ticks` in `BattleSnapshot`, zero without a deadline. This changes the encoding, so `WORLD_PROTOCOL_VERSION` is 14. The `world.v8` subprotocol name stays, as it did from version 8 to 13, because the handshake already rejects another version. The clock is not saved. A recovered fight restarts the current turn.

## Bodies

- `Life` supplies the wounded posture below 30 percent HP, the acting emphasis, the recoil by share of maximum HP, and a 0.6 second fall in every draw path.
- Monsters breathe by temperament: hounds, shells, sentinels, bells and hovering spirits.
- Heroes stand with lowered hips and planted boots. Each order has its own wind-up and release. The Wave emote is no longer a cast.
- A cast gathers for 0.16 s, then the projectile flies for 0.14 to 0.22 s. Automatic fighters act at 70 percent of that time.
- Impacts of one cast land together, followed by a pause of 0.05 s, or 0.08 s for a backstab or a defeat.
- Walking eases only on the first and last tile.
- Automatic attacks emit `CastStarted` with spell zero, so heals, guards and absorbed hits also have a wind-up and the client never guesses an attacker.

## Camera

The default distance is 30 m, the closest tested value that keeps all 169 cells in the safe area. The goal is `center + gain * (focus - center) + pan`, limited to 6.5 m, with `gain = clamp((40 - distance) / 30, 0, 0.8)`. An exact critically damped step gives the same path at 30 and 144 Hz.

The focus has a 1.2 m dead zone and a 0.45 s hold. An armed spell freezes the lens. If a legal target is outside the safe area, the lens moves once to the center first. A click during that move is ignored and keeps the spell armed. A manual pan holds for 3 s, then drains.

| Input | Action |
|---|---|
| Space | Ready in placement, End Turn on the own turn, recenter in every other live state |
| Home | Recenter, always |
| V | Follow Active on or off, remembered |
| WASD, arrows, right-drag, two fingers | Pan |
| Middle-drag, Q, E, wheel, pinch | Orbit and zoom |
| Alt | Show all numbers while held |

The battle shadow frustum is centered on the board, not on the moving lens.

## Procedural arenas

Public patrols draw a new 13 by 13 arena at each reservation. Silent Crypt, Sunken Belfry, the practice ring and the rehearsal keep their authored boards. `public(mob_id)` is the only switch, so a new dungeon is fixed by default.

The seed mixes the zone, the patrol, the reservation number and the position. The generator picks one of six constellations (board IDs 8 to 13), shifts the pads, grows an outline, and carves pits and pillars in half-turn pairs. It tries 16 times and otherwise keeps the authored template. No rule is relaxed. The code is native only and costs the browser nothing.

An accepted board has 96 to 150 floor cells in one component, equals its own half turn, keeps opposing pads at least 7 cells apart, gives each pad two exits, and cannot be separated by one body. Neither side sees a range-4 line within its first two steps.

`Arena.genesis` stores version, theme and seed. Recovery regenerates the board and compares it cell by cell. A board of an older generator version must pass the complete acceptance rule. A save without a seed must match an authored template, so saves from before this wave still load.

**Rollback.** A server from before this wave refuses a fight on boards 8 to 13. Drain public fights before a rollback.

## Verification

| Layer | Content |
|---|---|
| Kani in `sim-math` | Exact half turn, preserved partition and distance, bounded flood, component closure, flood and half turn commute, paired cuts, separation of at least 7 with disjoint teams, bounded draws. Two negative controls |
| Rust | 20,000 seeds through an independent audit, stored digests, recovery and ten kinds of damage |
| Stateright `combat_lifecycle_v2` | Board frozen until release, distinct placements, companion swap, one rematch |
| Replay | Recovery, rematch, swap and shared deadline on the real rules |

Connection and equal path lengths follow by induction from the proved steps. The induction is a paper argument. Sight-line symmetry is tested, not proved.

## Consequences

The raw ceiling stays at 786,432 bytes. Two clamps with runtime bounds had linked the float formatter. Constant bounds remove about 22 KiB, and `wasm-build` now fails if that text returns.

Not included: a swap between humans, edge panning, a shake strength option, new hero clips, and new pillar or pit meshes. The theme changes only terrain density.

A browser review of readability and comfort is still required on both renderers.

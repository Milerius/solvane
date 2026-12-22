# ADR-0039: Tactical hover preview, path breadcrumbs and combat feedback

Accepted on 2026-12-22 for Wave 36, Track 2.

```decision
status: accepted
```

Extends [ADR-0034](ADR-0034-living-tactical-combat-hud-animation-camera-and-procedural-arenas.md), [ADR-0037](ADR-0037-wakfu-fight-camera-and-dungeon-ux.md), [ADR-0026](ADR-0026-tactical-arenas-group-fights-elemental-ways-and-12-spell-kits.md), [ADR-0030](ADR-0030-hot-reload-content-tables-and-server-luau-scripting.md) and [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md).

This record **replaces the forecast line and the hit-stop values of ADR-0034**. The forecast is now per fighter and covers the whole cast, and a pause exists only after a heavy blow. The rest of those records stands.

## Summary

Hovering a tile with an armed spell shows the exact result of that cast on every fighter, before it is cast. The browser gets it by running the room's own spell resolver on a copy of the visible fight, so there is no second formula that could drift. A blocked tile names and paints the pillar or fighter that hides it. A walk shows one numbered pip per step, its MP cost and a warning when leaving costs extra. Heavy blows stop time for 55 ms and lift the lens by at most 0.14 m. Popups carry the element, the guard that was absorbed and the defeat, each on its own line. No game rule, wire field or protocol version changes.

## Context

Before this wave the hover had these faults:

1. The client held its own description of a cast in `forecast.rs`. It knew damage, a push and a collision. It did not know passives, consumed states, applied states, fields on the ground, heals, shields or the third and fourth instruction of a spell.
2. The result was one text line. With several targets it showed a count, not a result for each fighter.
3. A tile without line of sight was red, but the player had to guess which pillar or body was in the way.
4. A walk showed its target tile and no route. The cost of leaving melee appeared only after the click.
5. Turn changes were visible only in the permanent strip and the turn order.
6. Every hit had a pause of 50 to 80 ms and the lens moved by 6 to 14 mm. Light and heavy hits felt the same, and nobody could see the shake.
7. Popups had no element. Two numbers in one moment were drawn on top of each other. Damage taken by a guard looked like lost health.

The raw WASM module had about 3 KB free under its hard ceiling of 786,432 bytes, and the next track also needs space.

## 1. One source of truth

Code: `crates/sim-math/src/preview.rs`, `crates/sim-core/src/world/combat/forecast.rs`, `effects.rs`, `talents.rs`.

### 1.1 Decision

`preview_cast(view, spell, target)` builds a throwaway `ActiveBattle` from a `BattleView`, checks the target with the room's `Arena::validate`, runs the room's `resolve_spell` once, and returns the difference between both states. `BattleView` is implemented by the live room and by the wire snapshot, so the server tests and the browser call the same function.

What follows from this:

- Order of instructions, elemental reactions, facing, resistance, guard, caps, passives, collisions, pit damage, field triggers and state changes are covered without any preview code of their own.
- A new spell or a new passive is previewed on the day it is added.
- A bug in a rule is shown by the hover before the player clicks. That is correct, because the room has the same bug.

Alternatives that were rejected:

| Alternative | Why not |
|---|---|
| Extend the former parallel description | Each of the 72 Way spells, the legacy kits and 12 passives would need a second implementation. This is the drift that the wave must remove |
| Ask the server on every hover | A round trip per tile, new wire messages, and load for data the client already has |
| Move the whole resolver into `sim-math` | It works on fighters, boards and events. `sim-math` holds scalars only by law |

### 1.2 Shared scalar functions

The numeric steps live in `sim-math` and are called by the resolver itself, not only by the preview:

| Function | Rule |
|---|---|
| `preview_strike(hp, shield, power, facing, resist)` | Facing scales the power, resistance scales the result, guard absorbs before health. Each stage rounds down once |
| `preview_push(steps, closed, pits)` | Slide along a lane given as two bit masks. The first closed tile stops it and costs 8, or 12 at a pit |
| `preview_aid(amount, current, cap)` | Heal or shield below its cap |

The former loop that walked tile by tile in `displace` and the former subtraction in heal and shield are gone. The pit value 12 also roots, as before.

### 1.3 Line of sight

`TacticalBoard::line_blocker` returns the first tile that stops the ray. `has_line_of_sight` is now `line_blocker(..).is_none()`, so visibility and the named blocker cannot disagree. A ray that passes exactly through a corner between two closed tiles reports the one next to it on the X axis.

A spell that ignores sight is never marked as blocked. Before, its tiles were red although the room accepted them.

### 1.4 What is not a rule here

- No spell removes AP or MP from a target, so no such delta is shown. The only consequence for movement is Rooted, which is shown as a state. A passive can return 1 MP to the caster, and this is shown.
- Solvane has no random critical hit. The bonus hit is the backstab with 25 percent more power. Popups and the hit-stop treat it as the critical hit.
- The chip never shows the AP cost of the caster, because the readout at the tile has it.

## 2. Hover with a spell

Code: `world_state/tactics.rs`, `world_state/tactics/forecast.rs`, `hud.rs`, `static/js/ui/battle_preview.js`, `static/js/ui/plates.js`, `static/css/plates.css`.

### 2.1 Bridge

The forecast is computed once when the hovered tile changes, and cleared when the spell, the turn or the snapshot changes. `Game.combat_forecast` returns integers:

| Record | Meaning |
|---|---|
| empty | Nothing to show |
| `1, total, ap, mp` | A walk. `total` includes the MP lost by leaving melee |
| `2` | In range, no legal target |
| `3, tile` | No line of sight. `tile` is `y * 13 + x` of the blocker |
| `7` | Out of range |
| `4, fighters...` | A blink |
| `6, fighters...` | A cast |

A fighter has nine words: slot, damage of the strike, facing bonus in percent, tiles moved plus 256 for a pull, points lost after the shove, resistance plus 100, health after, guard after, and state bits plus 256 per MP gained. Opponents come first, then the side of the caster.

`Game.combat_floaters` also returns the screen points of the preview, projected with the live lens on every frame:

| Kind | Point |
|---:|---|
| 15 | The tile where a pushed, pulled or blinking fighter stops, with its slot |
| 16 | The plate of a fighter, unchanged |
| 17 | The hovered tile is 0. In a walk each step back toward the hero counts up |
| 18 | The tile that blocks the sight |

Kind 14 is gone.

### 2.2 Chip on the plate

Each changed fighter gets a chip above its plate. The first entry is large and has the glyph and color of the element. Then follow guard lost, heal, shield, push or pull with its distance, collision, MP, `KO!` and each new state. Examples from the tests: `−20 · Shield −10 · Push 2 · collision +8 · KO!`, `+12 Shield · +1 MP · +Guarded`, `Shield −5 · +Shocked`.

- The number is the health that is really lost. Overkill and the part taken by the guard are not in it.
- An immune boss answers with `−0`, so the player learns that the hit does nothing.
- The health bar shows the part that would be drained as a pulsing segment, and a heal as a striped one.
- A defeat turns the chip and the plate red with a gold line.
- Allies hit by a heal or shield get a green chip without an element glyph, because aid has no element.

### 2.3 Readout at the tile

The readout under the hovered tile shows the element, the AP and LP cost, and one reason: the resistance or weakness of a single target, the number of targets, `Line of sight blocked`, `Out of range`, `In range`, `Teleport here` or `No foes in area`. A flank or backstab adds its badge. The same content is one sentence in the live region for screen readers, including states that would be consumed.

### 2.4 Board

- The whole area of the spell is lit, limited to floor that the blast can reach. Pits transmit it and pillars stop it, as in the room.
- The blocker is painted crimson. A pillar gets it in the shader over its full height, a fighter's tile gets the threat color, and a crimson cross marks the tile in the HUD.
- The stop of a pushed fighter has a marker with its collision damage.

## 3. Walking

With no spell armed, a reachable tile shows its route. Every step has a numbered pip and the last one a badge such as `3 MP`. The tile of the hero has no pip. The route comes from `BattlePreview`, the search that the room uses.

If leaving melee costs points, pips and badge turn orange and the line `⚠ Tackled! −1 AP / −2 MP` appears. The badge then shows the full price, steps plus lost MP.

## 4. Impact

Code: `world_state/tactics/choreography.rs`, `choreography/step.rs`, `burst.rs`, `camera/fight.rs`.

**Heavy** is a backstab, a defeat, or a hit or flank for at least a quarter of the maximum health. Heals, shields, ticks and collisions are never heavy.

- **Hit-stop.** 55 ms after the last heavy blow of one cast. The next motion waits, the popups run on. A light hit has no pause.
- **Shake.** The eye and its target rise together along a damped sine. The amplitude is 0.14 m for a defeat and 0.10 m for other heavy blows, cut at 0.14 m in the lens. It is exactly zero from 180 ms, so a resting lens never drifts. Picking uses the same lens, so a click during the shake hits the tile under the pointer. A new fight and the end of a fight reset it.
- **Reduced motion.** No shake at all, and a running one ends in the same frame. The hit-stop stays, because it moves nothing.

The former impulse of 6 to 14 mm on every hit is gone.

## 5. Popups

Code: `static/js/ui/targets.js`, `static/css/plates.css`.

- A number has the color and the glyph of its element: a sun for Solar in amber, a drop for Tide in azure, a feather for Gale in emerald, a leaf for Root in moss gold. The four shapes differ, so color is not the only sign. The element of a monster comes from its species. A collision has no element.
- The guard's share is a separate pale number such as `−12 Shield`. A blow that the guard stops completely shows only that.
- A backstab and a defeat are larger, tilt slightly and have a short burst of light behind them.
- Every popup of one fighter has its own line, 30 px apart, the newest at the bottom. A blow bends right, its guard, its collision and any aid bend left, and a defeat goes straight up. The rise slows like a thrown object. Older popups always stay above newer ones, so no two can overlap at any age. The first version gave each cause its own start height. A test showed gaps of 12 px between numbers that are 34 px tall, so it was replaced by this single stack.
- The word is `amount | absorbed << 16` and the kind is `kind | slot << 8 | (element + 1) << 16`.

## 6. Turn flash

`#turn-flash` shows `Your Turn` in gold, or `[Name]'s Turn` in slate for an ally and crimson for an opponent, for 850 ms at the top center. It has `pointer-events: none`, and it ends on the clock of the page and not on an animation event, so a hidden tab cannot leave it open. A new turn replaces it, a redraw does not restart it, and the end of the fight removes it. It is a `status` region, so it is announced without taking focus.

The permanent strip `#turn-banner` stays. It has another purpose and other tests, so the flash has its own element.

## 7. WASM size

The ceiling did not move. All text, layout, color and motion is JavaScript and CSS, and the shader change is outside the module.

| Step | Bytes | Free |
|---|---:|---:|
| Baseline of this branch | 783,985 | 2,447 |
| Hover through the resolver, before any saving | 790,434 | -4,002 |
| Former parallel description removed, small trims | 784,704 | 1,728 |
| The registration required by ADR-0022 restored | 788,338 | -1,906 |
| Footprint and hits from one call, array defaults | 788,507 | -2,075 |
| One indexed access in passives and effects | 787,918 | -1,486 |
| One borrow accessor for the bridge | 785,815 | 617 |
| One more `-Oz` round after the low-memory pass | 784,153 | 2,279 |

The final number of the published file is in the [receipt](../tracker/t039-verification.txt).

What this taught:

- **A short form can cost more than it looks.** `insert_resource(Messages::default())` is 3.6 KB smaller than `init_resource::<Messages<_>>()`. It was tried and taken back, because the gate for ADR-0022 requires the second form. The gate was not changed.
- **Each indexed or borrowed access has its own panic site** of 16 bytes plus its check. `talents.rs` had 36 of them that the browser now links. The 83 separate `self.0.borrow()` calls of the exported methods cost 2.1 KB. They now go through `Game::app` and `Game::app_mut`. The behavior is the same, but the message of a double borrow names the accessor and no longer the exported method.
- **Sizes before `wasm-opt` are not a guide.** The merge of footprint and hits removed code before the optimizer and added 169 bytes after it. It was kept because it is one call instead of two. One accessor for the fighters in the passives saved 582 bytes on this branch and added 481 to the module merged with `main`, so it was dropped.
- **The optimizer had one round left.** Other orders of the existing passes saved at most 300 bytes. A last `--low-memory-unused --converge -Oz` after the constant folding saves 1,662 here and 1,649 on the merged module. It uses only flags that the pipeline already had, and `shrink_web` keeps a pass only when its result is smaller.
- `rotate_right` on small arrays, `trim_start` and derived array defaults each link a general routine. They were replaced by forms with the same result.

## 8. Verification

| Layer | Content |
|---|---|
| Kani, 7 new harnesses, 45 in total | See below |
| `sim-math` tests | Every power from 0 to 4095 with 3 facings and every resistance from -50 to 75, on both sides of a broken guard and of a lethal blow. All 65,536 lanes with 10 lengths. Limits and saturation |
| `sim-core` tests | `every_spell_and_tile_previews_the_exact_room_result_for_both_sides`: 240 random crowded fights, all 72 Way spells and all legacy kits on all 169 tiles, with allies, passives, traps, states and an immune boss. The hover is compared with the real room after the same cast, in both directions: every shown fighter matches and every changed fighter is shown |
| `sim-core` tests | The named blocker lies between both ends, and the ray goes farther without it. The area stops at pillars |
| `server-zone` tests | The hover on the wire snapshot equals the next snapshot of the live room |
| Client tests | Records, pull and push, screen points, element, absorbed guard, 53 to 57 ms of pause measured in 1 ms frames, no pause and no shake for a light hit, no shake with reduced motion, picking during a shake |
| Node tests | `combat_preview_test.mjs`: chips, drained life, pushes, pulls, collisions, areas on both sides, immune foes, blocked and distant tiles, pips and warning, the flash, popups and their spacing, reduced motion, five languages, and no DOM writes on a still board |

### 8.1 What Kani proves

| Harness | Input |
|---|---|
| `preview_strike_from_the_front`, `_side` and `_back` `_equals_the_staged_rule` | Any health and guard up to 65,535, any power up to 255, any 16-bit resistance |
| `preview_strike_absorbs_any_neutral_blow_exactly_once` | Any 32-bit health, guard and blow whose sum of health and guard fits, without facing or resistance |
| `preview_push_equals_the_tile_by_tile_walk` | Any lane and pit mask, up to 12 steps, the longest lane of the board |
| `preview_aid_fills_up_to_the_cap_and_never_past_it` | Any 32-bit values |
| `a_preview_without_guard_would_lie` | Negative control, must fail |

**The power in the first three is bounded at 255, not at the highest power of the game.** The rule divides by 1000 and then by 100. A solver sees each division as free numbers with a side condition, and two in a row did not finish for a power of 4095 in seven different formulations. The unit test closes that gap by trying every value up to 4095. Above 4095 the claim rests on the same code path and the saturation test.

The Kani proofs cover scalar functions. That the hover equals the room for whole casts is not a proof but the property test above, and it follows from both running the same function.

### 8.2 Break the fix

Every new proof and the main tests of the hover were seen to fail with a wrong rule. Five faults were put into copies of the scalar rules or proofs, and eight into the hover and sight code. All thirteen were caught. The list is in the receipt.

Three defects of this wave were found this way and fixed:

- With a spell armed, no screen point was sent for the hovered tile. The readout with cost, resistance and reason would never have appeared in the game. The Node tests script these points and could not see it. The Rust test `every_path_tile_and_the_exact_cover_have_a_screen_point` did.
- The popups of one moment overlapped, see section 5.
- Mutation testing showed that no unit test let a guard survive a blow. The rule was right, and Kani covered it. The case was added.

## 9. Known limits

- **Tuned rules.** ADR-0030 lets the server change AP, LP, range and power of a Way spell while it runs. The browser has the compiled table and does not receive the changed one. In a room with tuned rules the hover shows compiled numbers. This limit existed before, and the server stays the authority. Sending the row with the spell book would fix it and needs a wire change.
- **Bell of the Archon.** A strike on the bell has no fighter to change, so it shows its area and cost but no chip.
- **The hover shows the present.** Damage over time at the next turn and the answer of the opponent are not in it.
- **Dense crowds.** Chips move with their plates. Plates move apart in at most three steps, so long chips of adjacent fighters can still touch.
- **No browser was opened for this wave.** Comfort of the shake and pause, contrast of the crimson pillar on both renderers, and the position of the flash need a review at 1920x1080 and on a phone.

## 10. Consequences

- A rule change in `resolve_spell` changes the hover in the same build. `dist/` and the server must be deployed together, as before.
- `sim_core::preview_hit` still returns the list of fighters. Its entries now hold the state after the whole cast, and it includes allies and the caster. `preview_cast` adds the area and `sight_blocker` the cover.
- Track 1 can read `Burst.tint`, `heavy` and `absorbed` for its particles. It has very little space in the module, so effects should be shaders, assets and JavaScript.
- `main` received ADR-0038 after this branch started. Both waves edit `fx.rs`, `fx.frag`, `tactics.rs`, `discovery.rs`, `dungeon.rs` and the combat module, and both use the same WASM budget. A trial merge with `main` at `0f14643` measured 786,855 bytes without the last optimizer round, which is 423 over the ceiling, and 785,206 with it, which leaves 1,226. It conflicts in five files: `world_state/schedule.rs` (both sides made the same array trim, take the one of `main`), `sim-math/src/lib.rs` (keep both module lists), the two tracker tables and the formal manifest. Only the size of that merge was checked, not its tests.
- `HIT_STOP` and the two shake amplitudes are single constants. They are the first thing to tune after a playtest.

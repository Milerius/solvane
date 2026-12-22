# ADR-0037: Fight camera, board views and dungeon pack UX

Accepted on 2026-12-22 for Wave 35, Track 2.

```decision
status: accepted
```

Extends [ADR-0034](ADR-0034-living-tactical-combat-hud-animation-camera-and-procedural-arenas.md), [ADR-0031](ADR-0031-native-webgpu-backend-wgsl-and-webgl2-fallback.md), [ADR-0032](ADR-0032-sun-ink-cinema-4k-pbr-hdr-bloom-ssr-and-csm.md), [ADR-0025](ADR-0025-act1-dungeons-professions-and-set-bonuses.md) and [ADR-0022](ADR-0022-true-bevy-ecs-event-bus-and-architectural-ratchets.md). The evidence is in the [Bouftou dungeon and camera study](../design/WAKFU_BOUFTOU_DUNGEON_AND_CAMERA_REA_DEEP_DIVE.md).

This record **replaces the Camera section of ADR-0034** and the statement in ADR-0031 and ADR-0032 that the frame uniform has 464 bytes. It now has 480. The rest of those records stands.

## Summary

The fight lens shows the whole board at the first frame, follows all living fighters without delay, and stays where the player puts it. The board has three views and the walls have three opacities, both driven by one shared uniform. Dungeon packs stand as living groups, a card and a two-button wheel replace the blind click, and the result banner leaves the room visible. The server rules, the wire format and the protocol version do not change.

## Context

The lens of ADR-0034 had five faults that players could feel:

1. A 1.2 m dead zone and a 0.45 s hold delayed every focus change.
2. The goal was smoothed and then the camera followed the smoothed goal, so each move was damped twice.
3. The goal looked at one point of interest. The other fighters could leave the screen.
4. A manual pan drained after 3 s. The lens pulled away from the player during an enemy turn.
5. A tile click was ignored while the lens moved.

The surroundings of a fight turned cold blue in one frame. Walls in front of the board vanished without a choice. Dungeon packs showed only the one or two enemies of the room. The victory window covered the room it was won in.

## 1. Fight camera

Code: `crates/client-web/src/camera/fight.rs`, `crates/client-web/src/camera.rs`, `crates/sim-math/src/lens.rs`.

### 1.1 States

`FightCameraMode` has four states. Its numeric order is the contract with the browser.

| Code | State | Goal of the ground target |
|---:|---|---|
| 0 | `Placement` | The aim of the exact fit, see 1.4 |
| 1 | `Intelligent` | The weighted centre of all living fighters. The default of a live fight |
| 2 | `CenterActive` | The acting fighter. Chosen with the `Lock` follow profile |
| 3 | `ManualDrag` | The point the player chose |

The state is derived each frame from the phase and the follow profile. `ManualDrag` is the exception. It wins over every other state, across turns, walks, spells, phase changes and profile changes. Only `recenter()` ends it, or the end of the fight.

A drag of the mouse, a two-finger drag, WASD or arrows, and a double-click on a fighter card all enter `ManualDrag`. The wheel only changes the distance and does not leave the current state.

### 1.2 Weighted centre

Every living fighter counts at its shown position, so the lens moves with a walking body and not with the last snapshot. An ally weighs 12 and a monster 10. The focused fighter weighs its own base times the number of living fighters, which is about half of the total. The worst mix gives it 5/11.

The focus is the fighter that is shown acting. It changes on the frame a turn starts and on the frame a walk starts. A spell replaces the position of its caster with `0.6 * caster + 0.4 * target cell` for 650 ms, then the actor returns.

There is no dead zone and no dwell in the tight profile. A defeated fighter leaves the centre as soon as its shown HP is zero.

### 1.3 One spring

`FightCamera::step` in `sim-math` moves four axes: target X, Y, Z and eye distance. Each axis takes one exact critically damped step, so 30 and 144 Hz give the same path and nothing overshoots.

- The goal, the old position and the result are bounded by the walkable box plus 1.25 m, and the distance by 14 to 36 m.
- Speed is limited to 400 m/s, the frame to 0.5 s and the rate to 20 rad/s. A stalled tab therefore cannot throw the lens.
- The caller supplies `exp(-omega * dt)`. The kernel stays free of transcendental functions, and Kani can treat the factor as any number.
- `max` followed by `min` drops NaN. Every finite, infinite or NaN input gives a finite result inside the bounds.

| Profile | Rate | Behaviour |
|---|---:|---|
| Tight, default | 10 rad/s | Follows the centre at once |
| Soft | 4.5 rad/s | Rests while the goal stays within 80 px across and 45 px in depth of the target. The box is measured in CSS pixels, so it grows in metres with the distance |
| Lock | 10 rad/s | `CenterActive` |
| Distance, all profiles | 8.5 rad/s | |

The V key and the button in the turn order cycle the profiles. The choice is stored in `localStorage` under `solvane.lens`. The former key `solvane.follow` is ignored, because its two values do not map to three.

### 1.4 Exact fit

The opening frame contains every corner of every walkable tile and a 1.65 m body on each tile. It keeps 88 CSS px free on the right for the turn order, 110 px at the bottom for the console and 56 px at the top for the header.

For the current yaw and pitch, each point gives four linear conditions on the distance. The largest one per screen edge is enough, so the solution is closed and needs no search. The aim shifts along the ground until near and far, and left and right, touch their margins equally. The distance is limited to 18 to 34 m.

Balancing the aim matters. With the aim on the board centre, a 13 by 13 board needs about 34 m on a 16:9 screen, because the near corner is the tightest. The balanced aim needs about 26 m, so tiles are about a third larger.

**The division by `sqrt(res_scale)` from the study is not used.** The fit already works in CSS pixels, so it adapts to the resolution. A second factor above 1 would bring the lens closer than the fit at 1080p and push tiles under the HUD, which breaks the rule that all tiles are visible.

On entry, the target and the distance jump to the fit on the first frame. Yaw and pitch still turn from the exploration view for about half a second. The fit is solved again on each of those frames, so the board stays complete during the turn. The pitch is 0.78 rad.

The player's yaw, pitch and distance are saved when the fight starts. They return smoothly when it ends. A dungeon that opens its next board inside one fight fits the new board and keeps the first saved values.

### 1.5 Input

| Input | Action |
|---|---|
| Right-drag, middle-drag | Pan. The pressed ground stays under the pointer |
| Two fingers | Pan and zoom |
| WASD, arrows | Pan while held |
| Wheel, pinch | Distance, 14 to 36 m in a fight, 7.5 to 25 m outside |
| Alt with right-drag or middle-drag, Q, E | Orbit |
| C, Home, the `Recenter Camera (C)` pill, Space outside the own turn | Return the lens to the fight |
| Right-click, middle-click | Disarm the selected spell |

A press becomes a drag at 14 CSS px from its start (`dx*dx + dy*dy >= 196`). It never becomes a click again, even if the pointer returns. The first pan step contains the whole way, so there is no jump at the threshold. A drag keeps the armed spell. Touch uses the same 14 px.

Tile clicks are accepted while the lens glides. The former check that ignored them is gone, together with the freeze of the lens while a spell is armed and the single reframe toward an invisible target. The four states now decide the goal, and the player can pan while aiming.

The pill sits in the turn banner and exists only in `ManualDrag`. C keeps its other meaning, the level reward, while the result banner is open.

Reduced motion replaces each glide with a jump. A cinematic flyover keeps priority over the fight lens.

## 2. Board views, walls and dimming

Code: `crates/client-web/src/world_state/tactics/board_view.rs`, `light.frag`, `fx.frag`, `fx.vert`, `botanical.frag`, `assets/shaders_wgsl/common_frame.wgsl`, `world.wgsl`, `cinema_world.wgsl`.

### 2.1 Choices

| Key | Order |
|---|---|
| T | Scenic, Semi-Tactical, Full-Tactical |
| O | Ghost 0.4 (default), Hidden 0.0, Opaque 1.0 |

- **Scenic** keeps the real ground under translucent tiles.
- **Semi-Tactical** keeps the real ground, draws every tile edge and gives cover a bright border.
- **Full-Tactical** is the plain two-tone board that existed before. It hides plants and ambient particles.

Two icons at the bottom right show the state with three dots and a localized tooltip. Both choices outlive a fight and a reconnect within the page. They are read by no rule, and no intent leaves the browser.

### 2.2 Uniform

One lane was added to the frame data:

| Offset | Field | Representation |
| ---: | --- | --- |
| 464 | `combat_fx` | X exterior dimming 0 to 1, Y occluder opacity 0 to 1, Z tactical mode 0, 1 or 2, W x-ray radius in metres |

`FrameUniforms` is 480 bytes or 120 words. The offsets of all earlier fields are unchanged and the 512-byte ring stride still fits. WebGL2 receives the same four numbers as `u_combat_fx`. Without a fight the value is `(0, 1, 0, 0)`. W stays at 1.15 while a hero walks through a dungeon.

`BoardView` is the only source of the lane for both tracks of Wave 35. The occluder and tactical passes of [ADR-0038](ADR-0038-continuous-multi-room-dungeons-and-occlusion-shaders.md) read it in all three renderers.

### 2.3 Motion

- Dimming takes 500 ms in each direction with a smooth curve. It multiplies everything off the board by `mix(1, (0.50, 0.50, 0.52), dim)`. This replaces the cold factor `(0.39, 0.49, 0.59)`, which appeared in one frame.
- Walls fade out in 1000 ms, so the board opens without a flash. They return in 50 ms, so the choice of solid walls answers at once.
- Dimming ends with the last blow, not with the banner. The room is bright behind the result.
- The board mask outlives the fight until dimming and walls have finished. Otherwise the last frames would lose the shape of the board. `arena.w` is -1 for that time, so a retired pit cannot open the live ground.
- Reduced motion finishes both ramps in one frame.

### 2.4 What fades

- Scenery between the lens and the board takes the chosen opacity. Pixels are dropped by a fixed screen pattern, so no sorting and no blending is needed. The remaining pixels are darkened like glass, which keeps a ghost readable against the lit board.
- Props that stand on tiles leave together with the dimming, in every wall mode. They would hide a playable cell.
- Resonant pillars are never cut. They are a rule of the fight.
- `combat_fx.w` carries 1.15 m during a fight and on a walk through a dungeon. The occluder pass of ADR-0038 opens a soft window of that radius around a covered fighter, also through solid walls.

## 3. Dungeon packs

Code: `crates/client-web/src/world_state/rooms.rs`, `crates/client-web/src/render3d/scene/chambers.rs`, `crates/client-web/src/render3d/hero/scenery.rs`, `crates/client-web/static/js/ui/packs.js`.

### 3.1 Staging

A chamber draws four, five and then six bodies. The next chamber is staged too, because it shows through its grille. Only the pack of the current chamber can be hovered or engaged. The first ones are the pack that the server sent. The others are a retinue on free floor cells around it. They have no authority, no collision, no HP and no wire field, like the followers in ADR-0035.

- All bodies breathe and glance slowly, each with its own phase.
- Each second body sleeps. It sinks, leans and shows rising letters Z.
- A sleeper wakes when the hero is within 4.5 m. The change takes 0.8 m of the approach, so it never snaps. Every body then turns toward the hero.
- Only real enemies stand on a team ring.
- Reduced motion stops the breathing and the glance. Sleep stays visible, because it is information.

`State::staged` is the only source. Drawing, picking and the letters read it, so a visible body is always a clickable body.

### 3.2 Card

Hovering a pack in the world or in a chamber shows a dark card with the name, the total level, and one row per fighter. A row has a portrait, a gold crown for a boss or leader, the level, the HP where the room sends it, the role, and the element a species resists best and worst.

The card lists only real fighters. The others are counted as `+N onlookers, not fighting`. A larger number would promise a fight that does not happen.

Roles and elements live in a JavaScript table to save WASM bytes. A test compares every row with `species.rs` in `sim-core`.

A chamber sends no level. Its enemies are deployed at level one with scaled HP, so the card shows that level and the HP.

### 3.3 Wheel

A left press on a pack opens two buttons at the pointer: Engage and Inspect Bestiary. The press does not move the hero.

- **Engage** walks to the pack and starts the fight in reach. The order is repeated every 400 ms, because a roaming pack moves. It ends after 20 s, when a dialog opens or when the connection drops.
- **Inspect** opens the species, or the named champion that leads the pack.
- Right-click, Esc, a click elsewhere and any steering key close the wheel or cancel the walk.
- Tab and arrows move between the buttons. Enter and Space press them. Focus returns to the world.
- E and F still engage at once, also while the wheel is open.

### 3.4 Resonance badge

A badge at the top right shows the tier I to IV and the progress `1/3`, `2/3` or `Boss`. Tiers 0 to 3 of the existing state map to I to IV, so Story is I. The buttons at the gate carry the same numerals.

The first room shows the tier chosen at the gate, and each fight then confirms it. **A player who joins the party of someone else sees `?` until the first fight.** World protocol 15 of ADR-0038 now sends the admitted tier with the chamber and the stele rings use it. The badge does not read it yet.

When the badge changes, the page emits `Resonance {tier, room}` on its event bus. The stele of Track 1 needs only this event to light its rings. The practice hall shows no badge.

## 4. Result banner

The victory and defeat window is now a compact card over the live room. It has no backdrop. Its layer ignores the pointer and only the card reacts, so the lens can be moved behind it. A left press on a tile is still swallowed, because the fight is over.

The card shows turns, time, challenges, the resonance tier, XP with its bar, drops and the defeated pack with levels. The defeated pack is read from the last battle frame.

Continue, Space, Esc and Enter close it. Space keeps its meaning on another focused control of the card. It can still be closed without a connection.

## 5. Contract with Track 1

| Track 1 delivers | It can rely on |
|---|---|
| Continuous chamber geometry | `Camera::board` accepts any tile set and any size. The fit, the bounds and the soft box follow |
| Occluder and x-ray pass | `combat_fx.y` and `combat_fx.w`, already animated |
| Tactical pass | `combat_fx.z` with 0, 1 and 2 |
| Exterior dimming | `combat_fx.x`, already smooth |
| `Stele_Resonance` | The `Resonance` event |
| New chamber floors | Staging uses the floor mask of the room and skips blocked cells |

## 6. Not included

ADR-0038 has since added the walk through all chambers, the gate animation and the walk graph with its tests.

- **Stele dial and entrance tooltip** (study, 2.2.2 and 2.2.4).
- **New gate states in Stateright.** `dungeon_walkable_rooms` already proves `door_locked_until_clear`, `single_pack_engagement`, `boss_chest_idempotent` and `party_room_coherence`. This wave changes no gate rule. The tier is fixed before a run exists.
- **A server rule for the retinue.** Fighting four to six enemies would change balance, rewards and the encounter model.

## 7. Verification

| Layer | Content |
|---|---|
| Kani, 4 new harnesses, 38 in total | One axis is finite and stays in its span. The target stays in the padded box. The distance stays in 14 to 36 m and all numbers are finite. A negative control shows that a goal without a bound leaves the range |
| `sim-math` tests | Exact values of the step, limits of frame, rate and speed, and every mix of NaN and infinity |
| Camera tests | `weighted_centroid_active_holds_half_share`, `manual_drag_sticky_across_turn_changes`, `drag_threshold_14px_preserves_clicks`, `bubble_fit_contains_all_placement_tiles`, `zoom_save_restore_roundtrip`, `finite_no_nan_under_dt_spikes`, equal paths at each frame rate, the spell beat, the soft box, picking and reduced motion |
| World tests | 4, 5 and 6 bodies on free floor in every chamber, waking within 4.5 m, a smooth turn |
| Shader tests | Offset, size and word count of the uniform in Rust, JavaScript and WGSL. Naga validates all modules |
| Node tests | `fight_camera_test.mjs`: board and wall controls, pill, profiles, lens buttons, card, wheel, badge, banner, five languages |

Kani inputs are arbitrary bit patterns, NaN and infinity included. The box is assumed ordered and within 1000 km. The value of `exp` is not proved, it is any number. The proofs cover the step, not the choice of the goal.

The numbers of the final run are in [t037-verification.txt](../tracker/t037-verification.txt). The run on both tracks together is in [wave35-merge-verification.txt](../tracker/wave35-merge-verification.txt).

## 8. Consequences

- The raw WASM ceiling stays at 786,432 bytes. Species traits, view labels, card layout and wheel logic are JavaScript for that reason. The receipt records the space that is left, and Track 1 should add shaders and assets, not Rust.
- `Game.toggle_tactical_mode` and `Game.is_tactical_mode` are replaced by `Game.board_view`. `Game.combat_camera` returns the state code instead of a boolean. `dist/` must be rebuilt with the page.
- `Game.patrol_info` returns numbers for level, species and HP after each name. The page still reads the older form.
- The first click on a world pack no longer starts the fight. It costs one more press, and it removes fights that were started by accident. E and F are the fast path.
- The study asks for a pill text with `Space / C`. The pill names only C, because Space ends the turn on the own turn.
- The study and the first draft of this record used ADR number 0036. The Grand Guild Hall record of Wave 34 holds that number on `main`, so this record is 0037.
- No browser was opened for this wave. Comfort, contrast of ghosts on bright floors, the size of the letters Z and the banner position need a review at 1920x1080 on both renderers.

# Wave 33: Quest Audit, Crowd Bots and Living Ecology

Task T-035, 2026-12-22. Architecture decisions are in [ADR-0035](../adr/ADR-0035-story-reach-crowd-playback-and-derived-ecology.md). Command output is in [t035-verification.txt](../tracker/t035-verification.txt).

No browser was opened for this wave. Movement, prompts and draw calls were checked by automated tests. The animal poses were checked in still images rendered offline from the shader maths. Somebody still has to look at the running game on both renderers.

## 1. Quest audit

The report was right, and it was not the only quest bug. All 23 story steps, every island quest and every mainland quest were checked. Twelve problems were found and fixed.

### Bugs that could stop a quest

| # | Quest | What the player saw | Cause | Fix |
|---|---|---|---|---|
| 1 | The Other Half, A Seat for the Watch | The Map Table could not be inspected | The nearest free tile is 1.77 m from the table center and the reach was 1.5 m | Shrine reach is 3.0 m, other story stands 2.5 m |
| 2 | The Other Half and four other meetings | Talking to the Bellkeeper changed nothing | Dialogue never submitted the story step. The Ferrymaster, Tide-Cantor, Grove Archivist and Root-Warden had the same gap | Opening the dialogue submits the meeting, then the turn-in appears |
| 3 | The Other Half | The Map Table stayed dead until the talk was recorded | `span_line_seen` required `span_map_talk` | Both clues need only Q0.5 and work in either order |
| 4 | A Boatful of Stars | The Ferrymaster offered a step that the room rejected | The button checked Q1.3, not the voyage, and the sheet was stale after sailing | The button needs the recorded voyage. The sheet is read again on the quay |
| 5 | A Boatful of Stars | A round trip begun at Solmere never counted | Only boarding at Aethelwood set the voyage | A passenger who is aboard at the Aethelwood dock counts |
| 6 | The Nail in the Orchard | After a reconnect the north end refused, and the guide still pointed there | The crossing lives in the session, but its south end is saved | The south end is offered again and navigation goes back to it |
| 7 | The Nail in the Orchard | Talking to somebody halfway cancelled the crossing | Every accepted step overwrote the crossing flag | Only the two ends change it |

### Bugs that confused the player

| # | What the player saw | Fix |
|---|---|---|
| 8 | A prop with an unmet requirement showed nothing | It names the missing step, for example "Release the rescue line · Clear the Bell-Hounds at the west rail first" |
| 9 | Story actions worked only with the mouse | `E` and `F` run the top action, which has an `E / F` badge. The tracked story sorts first |
| 10 | Walk There stopped at the shrine door, or went to the far side of the table | The route continues after a door or pier, and ends on open floor beside the table |
| 11 | The rejection `quest_objective` had no text | Added in all five languages |
| 12 | Herb guidance could point at a patch that was still regrowing | It points at the closest ready Ley Herb |

The reach was also checked against walking people. Three story residents move, so the client and the room both measure from where the resident stands at that tick. The room adds a small allowance for the delay between seeing the prompt and pressing the key.

### Where each step can be used

| Place | Steps |
|---|---|
| Guild Shrine Map Table | `span_line_seen`, `span_tray_taken` |
| Bellkeeper | `span_map_talk`, `span_patch_accepted`, `span_patch_round`, `span_patch_square` |
| West rail | `span_line_released`, `span_place_left`, `span_place_right`, `span_place_glove` |
| Valdoria Waystone | `span_arch_answered`, `span_hatch_seen` |
| Solmere quay, abbey and stair | `tide_ferry_met`, `tide_cantor_met`, `tide_fork_taken`, `tide_step_sounded`, `tide_fork_returned` |
| Ancient Span, both ends | `root_span_south`, `root_span_crossed` |
| Spring, Watchtower and grove | `root_archivist_met`, `root_rubbing_matched`, `root_warden_met`, `root_peg_freed` |

### Tests that keep it fixed

- `world_room/tests/mainland/audit.rs` floods the walkable grid from each entrance and proves that every step, lesson, workshop and field objective can be reached. The Map Table must answer from every tile beside its collider.
- `quest_audit_test.mjs` plays all ten mainland quests three times, by `E`, by `F` and by click, and follows every island quest to its final action. It reads a catalog fixture that a Rust test compares with the live server catalog.
- The existing server journey in `tests/mainland.rs` wins the Sunken Belfry and settles the finale, The Hand Under the Bell.
- Five defects were planted in the client to test the Node audit. It caught all five.

## 2. Crowd bots

The room's `moving` flag was already honest. The fault was in playback and in what neighbouring regions received.

- **Walking in place:** every peer shared one 100 ms playback window. A late snapshot left the body at its goal while the feet kept walking. Each peer now has its own clock, and the feet come to rest 150 ms after real movement ends.
- **Teleporting:** poses that arrived late were squeezed into one short window. A window now lasts as long as the movement took plus one spare tick, with a limit of 0.35 s. Only a jump over 12 m, a change of space, or boarding snaps.
- **Vanishing at region borders:** bots were left out of the pages that neighbouring regions read. They are now included.
- **Failed routes:** a bot whose route fails tries a detour, then rests. It never marches against a wall.

Two tests run 60 bots for 1,200 ticks. The room test requires real displacement on every moving tick. The client replay gives these results:

| Stream | Longest walk on the spot | Largest step in one 60 Hz frame |
|---|---:|---:|
| Every snapshot arrives | 0.117 s | 0.074 m |
| Snapshots lost and late | 0.250 s | 0.162 m |

## 3. Living ecology

A pack now walks one metre, then stops for most of each six seconds. Each client works out what the pack does there from the tick, pack ID, species and nearby ground. No field was added to the wire, and every player sees the same activity.

| State | What it looks like | Who |
|---|---|---|
| Rest | Breathing, small head movements | All |
| Look | Slow head turn from side to side | All, and the only errand for Hollow Echo and Latchback |
| Graze | Head down in grass, with small leaves flying up | On or beside grass. Bell-Pups, Wild Bell-Hounds, Thorn-Sprouts and Briarbacks do it most |
| Drink | Head down with droplets | Beside water |
| Sniff | Nose to the ground with crumbs, followers circle | All |
| Notice | The leader stops its errand and faces a hero within 5 m | Any leader out of combat |

Gaits follow the ground really covered. Hounds trot with two bounces per stride. Sentinels and beetles prowl and sway. Sprouts and wisps hop. The Hollow Echo hovers.

Up to two followers walk beside their leader. They trail while it moves, take turns eating and keeping watch, step aside when it turns, and stay out of water and walls. Any drawn member can be clicked to start the encounter. Reduced motion keeps animals calm at their stops.

WebGPU and WebGL2 use the same poses, particles and bend constants. A test compares the numeric constants in the two shaders.

One older bug was fixed on the way: packs 17 and 18 could jump about 3 m in the middle of a walk, because their side was chosen again at every step.

## 4. Test leak found during verification

`mount_replay.mjs` replaced the global `MessageEvent` and did not put it back. Battle replays that ran later in the same process received empty messages, so two published-binary tests failed. The mount replay now restores the global. The game itself was not affected.

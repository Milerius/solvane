# ADR-0035: Story Reach, Crowd Playback and Derived Ecology

Accepted on 2026-12-22 for Wave 33. Extends [ADR-0013](ADR-0013-living-crowd-bots-and-realistic-nature.md) and [ADR-0021](ADR-0021-playable-dawnbreak-isle-and-act-1-story.md).

```decision
status: accepted
```

## Decision

**One function decides story reach.** `sim_core::story_in_reach` serves the client prompt and the room check. It measures from the live position of a walking resident at the given tick. `zone_registry::story_reach_mm` gives 3000 mm in the shrine and 2500 mm elsewhere. The room adds `STORY_GRACE_MM`, because an intent arrives a few ticks after the pose that offered it. The catalog sends the same radius.

**Dialogue is a typed intent, never a client credit.** Opening a resident's dialogue sends the ordinary story step. The room still checks distance and prior evidence, and the client shows the turn-in only after the confirmed sheet arrives.

**Each remote peer has its own playback clock.** Its window is the number of ticks the movement took plus one spare tick, up to 350 ms. Only a jump over 12 m, a change of space or boarding snaps.

**Bots are published in every region page.** One lane walks the whole crowd and a bot never hands off between regions, so its owner is the only source.

**Pack behaviour is derived, not replicated.** `sim_core::errand` is a pure function of pack ID, leader species, space, position and tick. Followers are presentation only. They have no authority, no collision and no wire field.

## Consequences

- A patrol circuit lasts 24 s instead of 8 s. Encounter checkpoints accept phases up to the new length, so older checkpoints still load.
- Remote peers are drawn about one tick later than before. In return, steady movement keeps a constant speed.
- Neighbour pages grow by the bots in other regions. Interest filtering still decides what each viewer receives.
- Followers can differ slightly between clients, because they integrate over display frames. The errand and the leader's route do not.
- Large packs draw two followers. The encounter still has its full size.

## Verification

Reachability is proved by flooding the walkable grid. Crowd playback is replayed for 60 bots over 1,200 ticks with a clean and a lossy stream. Modelled combat and session guards did not change, and the existing Stateright models and real-code replays pass. See [t035-verification.txt](../tracker/t035-verification.txt).

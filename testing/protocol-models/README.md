# Protocol verification

Run `just statechart-all` to check all five graphs. Run `just replay-formal` for
24 ECS, SQLite, actor and loopback tests. The [manifest](../formal-manifest.toml) records the
exact bounds and production files. Use `just formal-sync` to detect source drift.

The diagrams merge states with the same operator label. Every transition between
different labels is shown. Verification uses the full state, including retries,
failed commands, lease release and local dismissal. No property failed on the
restored models. Each negative control below was run separately with a broken guard.

## Revocation and content publication

`auth_revocation_and_hotreload` explored 69,038 states. It checks two
independent projections. Publishing rules leaves the owner epoch unchanged.
Revoking a session can cancel an admission, which leaves existing pins intact.
Only successful starts allocate a pin. No property compares the two projections.

* The HTTP stripe serializes an edit with logout, password reset and guest
  upgrade. A cancelled build request can outlive the stripe. The SQLite writer
  rechecks the session for queued builds and WebSocket writes. The actor
  prioritizes revocations, including lag recovery, before its next request.
  Delivery removes stale sessions and closes their outboxes. A transport
  awaiting admission also observes invalidation on its next fence poll.
* The serialized writer validates and archives a candidate before publishing.
  Battle admission selects the current rules in `combat_sheet`. Placement
  can commit after another publication. Joining and starting turns retain
  the original selection. Four symbolic identities suffice for two pins, the
  live handle and a fresh candidate. Only forgotten names can be reused.
* The real replays check both socket close frames through all three routes,
  a late actor request, stale database writes, and a fresh login. A staged
  version 1 placement crosses publication of version 2. Versions 1 and 3
  survive invalid edits, version 4 and recovery from the database.

Accepting stale HTTP claims failed after VerifyHttp, Logout, LockAndCheck and
WriteHttp. Allowing an invalid build through validation failed at publication.
The manifest records the seven independent failures and the restored bounds.

```mermaid
stateDiagram-v2
    Archived --> Live: swap
    Archived --> Pinned: swap
    Archived --> ReloadDuringAdmission: swap
    DifferentPins --> Pinned: finish
    DifferentPins --> Validating: reload
    Live --> Pinned: select rules
    Live --> Validating: reload
    NoticePending --> Serving: reconcile lag
    NoticePending --> Serving: revoke account
    Pinned --> DifferentPins: ready
    Pinned --> Live: finish
    Pinned --> Validating: reload
    Prepared --> Archived: persist
    Prepared --> Rejected: persist
    Rejected --> Validating: reload
    ReloadDuringAdmission --> Pinned: commit placement
    ReloadDuringAdmission --> Validating: reload
    Serving --> NoticePending: logout
    Serving --> NoticePending: reset password
    Serving --> NoticePending: upgrade guest
    Serving --> TwoSessions: admit
    TwoSessions --> NoticePending: logout
    TwoSessions --> NoticePending: reset password
    TwoSessions --> NoticePending: upgrade guest
    Validating --> Prepared: validate
    Validating --> Rejected: validate
    [*] --> Live
    [*] --> Serving
```

## Public patrol and reconnect

`combat_lifecycle_v2` explored 168,228 states.

Initiative alternates two allies and two enemies, skipping defeated enemies.
Recovery starts grace for every retained seat. A disconnected hero can resume.
A timeout passes the turn at 20 seconds and withdraws the seat at 30 seconds.
The next world step releases terminal leases. Continue or disconnect closes a result.

Allowing an earlier revision broke `no_stale_deploy_race` on the first Ready
from before the ally joined. The live lobby test rejected that Ready.

```mermaid
stateDiagram-v2
    GracePeriod --> Defeat: enemy response
    GracePeriod --> Retreat: grace expired
    GracePeriod --> TakingTurns: grace expired
    GracePeriod --> TakingTurns: resume seat
    GracePeriod --> Victory: last enemy down
    Placement --> GracePeriod: all ready
    Placement --> Retreat: grace expired
    Placement --> Retreat: placement timeout
    Placement --> Retreat: withdraw
    Placement --> TakingTurns: all ready
    Placement --> TakingTurns: placement timeout
    TakingTurns --> Defeat: enemy response
    TakingTurns --> GracePeriod: connection lost
    TakingTurns --> GracePeriod: restore checkpoint
    TakingTurns --> Retreat: withdraw
    TakingTurns --> Victory: last enemy down
    [*] --> Placement
```

## Walkable chambers

`dungeon_walkable_rooms` explored 220 states.

Each seat can wait across an unlocked door. The party must regroup to engage.
Boss clear grants loot. Opening the chest reveals the saved receipt per seat.
Recovery reconstructs the reveal mask from the durable visit.

Removing the seal check broke `door_locked_until_clear` on the first crossing,
`single_pack_engagement` when the second seat followed and
`boss_chest_idempotent` after bypassing both packs and clearing the boss.
The real room path returned `door_locked` at the first step of those traces.

```mermaid
stateDiagram-v2
    Boss --> PaidChest: clear
    ExploreFirst --> FirstPack: engage pack
    ExploreSecond --> SecondPack: engage pack
    ExploreThird --> Boss: engage pack
    FirstDoor --> ExploreSecond: last seat crosses
    FirstPack --> FirstDoor: clear
    PaidChest --> BothRevealed: reveal
    SecondDoor --> ExploreThird: last seat crosses
    SecondPack --> SecondDoor: clear
    [*] --> ExploreFirst
```

## Equipment and crafting

`paperdoll_craft_economy` explored 15,036 states.

The writer validates the final candidate after removing a displaced offhand.
Crafting and altar receipts have separate keys. An aborted candidate leaves all
balances unchanged. An active reservation blocks gear edits and new workshop
orders. Releasing it restores access.

Checking only Epic rarity broke `relic_and_epic_cap_enforced` after equipping
Unrung Heart and Tideglass. The SQLite replay rejected Tideglass.

```mermaid
stateDiagram-v2
    AltarPaid --> BothPaid: craft tonic
    EmptyLoadout --> AltarPaid: forge charm
    EmptyLoadout --> EquipmentUpdated: change equipment
    EmptyLoadout --> WorkshopPaid: craft tonic
    EquipmentUpdated --> AltarPaid: forge charm
    EquipmentUpdated --> WorkshopPaid: craft tonic
    WorkshopPaid --> BothPaid: forge charm
    [*] --> EmptyLoadout
```

## Packet retry

`combat_turn` explored 149 states.

Reconnect drops the previous packet and resets the socket sequence watermark.
Disabling the sequence guard broke `no_double_cast_on_retry` on a redelivered
cast in the existing negative-control test.

```mermaid
stateDiagram-v2
    Disconnected --> HeroReady: reconnect and resync
    EnemyTurn --> HeroReady: enemy turn ends
    HeroReady --> IntentInFlight: send cast intent
    HeroReady --> IntentInFlight: send end turn
    IntentInFlight --> Disconnected: network drop
    IntentInFlight --> EnemyTurn: server processes packet
    IntentInFlight --> HeroReady: server processes packet
    [*] --> HeroReady
```

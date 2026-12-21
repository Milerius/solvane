# ADR-0007 - World equipment and local prediction

- **Status** Accepted
- **Date** 2026-12-18
- **Task** T-020, Wave 4A-2
- **Scope** World protocol, account migration and client prediction under ADR-0006

## Context

The four sockets change the layout of the binary world messages. A saved
character can have no items in any socket, so zeroes cannot identify a legacy
account. The v4 client also had only 10,183 raw bytes available for equipment
and upcoming rendering work.

## Decision

Negotiate `world.v5` and use version 5 in the world envelope. A guest may
request initial equipment. Missing or invalid guest selections use the Order
preset. A signed join takes the saved character and loadout from the server.
Welcome carries the recipient's gear and each visible peer carries its own four
bytes. The combat protocol and the six-byte motion delta retain their formats.

Load a legacy roster with the preset for the saved class. Preserve explicit
empty slots. A PUT that omits equipment keeps the character's current slots.
Save the whole edit before the room publishes changes. Reject any edit with a
slot above three. The fitting drawer reads presets from the kernel through WASM.

A tab predicts one character. Keep its `FreePlayer` component and presentation
state together in one Bevy resource. Both the room and the client call the same
component methods for navigation, steering, gait and grounded movement. The
room retains the skiff clock, rider assignments, gameplay ledgers and spatial
queries. The client interpolates the skiff from snapshots.

## Consequences

Deploy the client and zone together. The client can omit the room's query and
clock machinery from its WASM bundle. Keep debug information stripped while
preserving the WebAssembly feature declarations needed by the optimizer.
Wave 4B can read `State::equip` for the local preview and remote gear.

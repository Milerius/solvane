# ADR-0033: Rideable Mounts and the Server-Authoritative Saddle

Accepted on 2026-12-22 for Wave 29-Code. Extends [ADR-0027](ADR-0027-full-paperdoll-rarities-relics-and-regional-panoplies.md) by opening paperdoll slot 11 and [ADR-0031](ADR-0031-native-webgpu-backend-wgsl-and-webgl2-fallback.md) by widening the skinned palette.

```decision
status: accepted
```

## Decision

**Slot 11 holds one of three mounts.** `kernel::mount::Mount` owns the keys and bonuses. Gear codes 49, 50 and 51 carry fixed vitality, initiative and mastery outside the item budget. Every hero owns the Sun Strider. The Reef Skimmer stall opens at `quest_done:Q2.1` and the Sky Drake stall at `quest_done:Q3.1`. The first saddling claims an open stall in the same transaction. `POST /api/dev/mounts` opens all three outside production.

**The room owns the saddle.** `ToggleMount` carries no payload. The room accepts it only in `SpaceId::Exterior`, outside a battle and off the skiff, with slot 11 filled. Rejections are `mount_unequipped`, `mount_forbidden` and `combat_busy`. Battle admission, shrine doors, skiffs and space changes dismount in the same step. The schedule repeats that rule for every rider outside open ground. The `mounted` flag is saved with the position and is restored only where a fresh request would be accepted.

**There is no speed on the wire to forge.** Steering is a normalized direction. `sim_math::ride_speed` scales 4400 or 2600 mm/s by 1.40, 1.45 or 1.55 in both the room and `FreePlayer`. The anti-bot scores needed no new threshold. Tests hold an unmounted hero to 440 mm per 100 ms for every steering magnitude.

**Peers replicate two bytes on foot and three with a mount.** `Ride { mount, mounted }` travels inside the peer record. World protocol 14 rejects older clients at the handshake.

**Mount motion lives in JavaScript.** After the last hero pack, `static/js/mounts.js` fetches `mounts_pack.glb`, keeps its vertex bytes, and hands WASM three plain meshes. It samples the clips, blends gaits by ground speed and returns one palette, one seat matrix and 18 rider joints per visible rider. Rust places them once for WebGL2 and WebGPU. The hips joint sits on the animated socket. A failed pack or pose leaves riders on foot.

**Palettes hold 32 bones.** The drake needs more than 24. This costs 128 vertex uniform vectors in WebGL2, whose floor is 256, and 2 KiB per actor in the WebGPU bone buffer.

## Consequences

- The starter isle is a separate space, so a new hero can equip and preview a mount there and ride after reaching the mainland.
- The pack atlas already carries painted coats. The four dye zones reach the shader with neutral colors. A later dye editor can fill them.
- `wasm-opt` gains a last `--low-memory-unused` pass. It assumes that no static data lies below byte 1024. The linker places the stack at 0 to 1 MiB and data above it. Revisit the flag if the memory layout changes.
- Trot cadence is capped at the top gait speeds, so hooves can slide slightly at full speed.

## Verification

Stateright `paperdoll_craft_economy` covers the stall, the toggle and the battle exit over 45,738 states. ECS and SQLite replays run the same steps. Kani checks the gait range, a unit test covers all 65,536 base speeds per stall, and Lean proves order for any bonus. `test/mount_replay.mjs` rides through the published binary on both renderers and checks the hips against the animated socket within 1 mm.

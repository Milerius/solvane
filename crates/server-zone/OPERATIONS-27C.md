# Operating Wave 27C

One regional process owns a SQLite writer and separate Bevy worlds for field copies and active dungeon runs. It serves `world.v8` protocol 13 on WebSocket and a protocol 13 WebTransport extension. Start it from the workspace root with `cargo run -p server-zone`. The default listener is `127.0.0.1:4200`.

Use the [original deployment, credential and recovery instructions](README.md) with the regional changes below.

## Regional placement

Choose a separate local `DB_PATH` and signing material per deployment. Set `SOLVANE_REGION` before starting a dedicated realm.

| Region | Realm | Optional remote directory hint |
| --- | --- | --- |
| `eu-west` | `orelia` | `SOLVANE_EU_WEST_ENDPOINT` |
| `us-east` | `vespera` | `SOLVANE_US_EAST_ENDPOINT` |
| `ap-northeast` | `kaelis` | `SOLVANE_AP_NORTHEAST_ENDPOINT` |

Leaving the region unset preserves shared local hosting of all three realm labels with `eu-west` as the default. Explicit placement binds the database to one realm. A database containing foreign characters must be partitioned offline first. The writer takes an exclusive advisory lock on the `.authority` sidecar through final close. Keep the sidecar in place and use local storage. Production uses full SQLite synchronization.

Switching to explicit placement requires fresh sessions. Dedicated signing and guest retry keys are scoped with the regional name so identical account IDs across ledgers cannot share sessions. For dedicated Ed25519 rotation, pin the former regional public key. The regional seed uses HMAC-SHA256 with the configured seed as key and `solvane/region/v1/<region>` as message.

`GET /health` reports `region`, `partition_status`, `transport_endpoint`, `field_shards`, `dungeon_shards` and total `shard_handoffs`. `GET /api/realms` reports regional placement, human counts and transport addresses. Hints must use `https://host/wt/world` or `wss://host/ws/world`. A remote realm is unavailable for local writes. An unknown address stays null. These are configuration hints with no cross-region forwarding or remote liveness claims.

Each realm starts Dawnbreak, Valdoria, Solmere and Aethelwood. New arrivals split at 450 players per copy with 512 hard seats. A paid instance has at most four seats and retires after 60 idle seconds following checkpoint. The router caps live private instances at 512 per process. Transfers reserve destination space, commit the generation, pose, discovery bits and any admission costs in one writer savepoint, then move the ECS components, ordered input and existing socket. A stale generation cannot write a later checkpoint. Keep the lease and receipt tables in backups.

## Visibility

The server puts each character in a signed 16 m cell. It checks visibility within the same realm, copy, coordinate space and private run, entering at 35 m and retaining a visible peer through 42 m. It ranks shared party and combat members ahead of other players, then uses distance and character ID. A client sees itself plus at most 48 other characters. Read-only exterior neighbor pages expire after two ticks. They cannot authorize interaction.

## Transport

`GET /api/transport` returns `webtransport_enabled`, `wt_url`, `cert_sha256_base64`, `ws_fallback`, `region` and `protocol_version`. `/ws/world` remains available independently. The [binary extension](WEBTRANSPORT-27C.md) describes the client handshake, reliable commands, baseline installation, acknowledgements and steering.

- Loopback development generates a ten-day ECDSA leaf. Use the Base64-decoded SHA-256 pin as the browser certificate hash. The default UDP port is 4433 for HTTP port 4200 and ephemeral on other HTTP ports. A failed implicit development bind leaves WebSocket available.
- Supply `SOLVANE_WT_CERT` and `SOLVANE_WT_KEY` as PEM paths for production TLS. Choose a UDP address with `SOLVANE_WT_BIND`, normally `0.0.0.0:443`. Use `SOLVANE_WT_AUTHORITY` for the public host and optional port, required for wildcard binds. Set `SOLVANE_WT_ORIGIN` to the exact browser HTTPS origin when it differs from the authority. Allow UDP through ingress. Production uses platform trust and advertises no pin.
- Set `SOLVANE_WT_BIND=off` for WebSocket-only service. Production with no WT settings also stays WebSocket-only. Invalid explicit TLS or listener configuration fails startup.

## Server Luau

Package `data/scripts/dawnbreak_ambient.luau` and `data/scripts/belfry_boss_cues.luau` together, alongside `data/content`. Override the directory with `SOLVANE_SCRIPTS_DIR`. A missing default directory permits a legacy tables-only deployment. `SOLVANE_LUAU=off` selects native behavior.

The child process runs the server executable in `--luau-worker` mode before network or DB setup. It receives framed source text and bounded integer context over pipes with an empty environment. It creates a fresh frozen sandbox with no standard libraries. Authoring is restricted to acyclic, call-free `--!strict` functions with a single typed return. The grammar allows comparisons, bounded integer literals, addition and remainder. Ambient output is one bark index from 0 to 2. Belfry output is one of two existing cue keys. No script operation changes the simulation, rolls rewards or invokes a service.

The host checks all nine ambient contexts and three legal boss transitions off the tick thread. The active archive includes the sources, ABI and compiled digests. A resumed run recovers its pinned scripts. Invalid replacements preserve the previous bundle. After a restart with a bad edit on disk, the loader revalidates the last archived pair and accepts it only if the entire bundle still matches its original bytes. A 4 MiB VM allocator cap, a conservative static instruction bound, a 2 ms VM interrupt and an external 5 ms supervisor guard each execution. A failed startup loop probe or stalled worker disables cues. The supervisor kills and reaps a wedged child. Track `luau_enabled`, `luau_watchdog_us`, `luau_last_us`, `luau_p50_us` (up to 128 recent successful calls), `luau_calls` and `luau_faults` in health. The interpreter supports cosmetic cues only.

## Operations

`GET /health` includes `draining`, `content_version`, cumulative rate limits and shadow mutes, the highest live session's `bot_score`, and writer metrics. `antibot_audited` and `antibot_throttled` count entry transitions. `SOLVANE_ANTIBOT=observe` records evidence. `SOLVANE_ANTIBOT=enforce` also restricts public chat, emotes and repeated harvesting or workshop spam. Development defaults to enforcement. Production defaults to observation pending the human calibration gate in ADR-0029. Chat spam receives a private echo for a 15-minute cooldown. A separate transport budget can still return HTTP 429 with Retry-After or a sequenced world rejection.

World sockets keep one replaceable snapshot and up to 32 reliable frames per client. An overflowing reliable queue or a two-second write stall closes that socket. WebTransport views keep self and up to 48 remote peers. The legacy WebSocket path retains its 32-player limit within 4,096 bytes and preserves all private battle information. Idle connections receive WebSocket control pings every ten seconds and close after thirty seconds without input. A browser offers `world.v8` and `session.<bearer>` as two subprotocols. Only `world.v8` is echoed.

Send SIGTERM or SIGINT to request shutdown. The server refuses new game requests, checkpoints poses and active encounters, closes sockets and joins the writer. Allow at least 30 seconds before a supervisor forces termination. A failed drain returns a nonzero exit status. Missing, invalid or mismatched saved state requires investigation before serving that encounter again.

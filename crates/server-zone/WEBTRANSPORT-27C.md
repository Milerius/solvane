# WebTransport extension for protocol 13

This document describes the optional server listener and its loopback reference receiver. The installed browser continues to use `world.v8`. This change contains no browser negotiation code. See [server configuration](OPERATIONS-27C.md) and [the connection tests](tests/backend/quic.rs).

## Discovery and session

Read `GET /api/transport`. Use the advertised HTTPS `wt_url` only with unreliable datagrams, a maximum datagram size of at least 670 bytes, protocol 13 and a permitted origin. In local development, decode the standard Base64 pin to 32 bytes and supply a `sha-256` certificate hash. Rediscover after a development restart. For normal TLS use the platform trust store.

The endpoint requires HTTP/3 CONNECT to `/wt/world`, matching authority and exact browser Origin. On unavailable UDP, timeout or unsupported transport, a client can cancel the attempt and open the advertised `/ws/world` with `world.v8` and `session.<bearer>`. Authentication rejection calls for a fresh login. The [fallback test](tests/backend/quic/resilience.rs) uses a 1,500 ms UDP attempt. The WebSocket still carries its original binary envelopes.

Open exactly one client bidirectional stream. Frame each record as little-endian `u16` length followed by 1 through 4,096 bytes, including the tag. A length excludes its own prefix. Transport reads can split or coalesce frames. Fixed-width fields below use little endian. Fields marked postcard use the workspace codec and its variable-length integers.

| Tag | Direction | Payload after tag |
| --- | --- | --- |
| `00` | Client | `u16` protocol 13, `u16` maximum datagram bytes, remaining bytes ASCII session bearer |
| `80` | Server | `u16` protocol 13 after signature, expiry and exact epoch validation |
| `01` | Client | A postcard `WorldClientEnvelope`, beginning with Join. Send Steer only on the datagram lane. |
| `81` | Server | A postcard `WorldServerEnvelope` for Welcome, Pong, combat, progression, rejection and other reliable results |
| `02`, `03`, `04` | Client | UTF-8 JSON with the same body as chat post, craft order or quest completion respectively |
| `05` | Client | Empty payload for authenticated chat history |
| `82` through `85` | Server | `u8` zero-based chunk index, `u8` chunk count, `u16` HTTP status and one response fragment. Concatenate in order. |
| `b0`, `b1` | Server | Baseline or membership patch as described below |
| `b2` | Server | Postcard tuple of view ID, last reliable sequence, online count, skiff, satchel, harvest mask and visible emotes |
| `b3` | Server | Two bytes. Kind 0 carries a Dawnbreak bark index 0 through 2. Kind 1 carries 0 for Bellkeeper or 1 for Archon. These are cosmetic. |

Authentication has three seconds and Join has five seconds. A new accepted socket replaces the previous seat. The server closes expired or revoked sessions on both transports. Ordered RPCs reuse HTTP authorization, error codes, request IDs and quotas. Wait for the relevant result before retrying a mutation and preserve its original request ID.

## Acknowledged pose views

A reliable installation starts with a 16-byte header. The bytes are tag, zero-based chunk index, total chunks, reserved zero, then `u32` view, `u32` tick and `u32` last applied steering sequence. Concatenate the payloads only after all chunks arrive. Each payload has at most 4,080 bytes. The entire body has at most 16 KiB.

- A baseline contains the postcard tuple `((u64 version, [u8; 32] digest), BTreeMap<u8, WorldPeerState>, BTreeMap<u8, MobSnapshot>)`. Slot 0 is self. Remote characters occupy 1 through 48 and dynamic actors occupy 49 through 64.
- A patch contains `(Vec<u8> removed, Vec<(u8, WorldPeerState)> heroes, Vec<(u8, MobSnapshot)> mobs, Vec<u8> motion)`. Start at the acknowledged tick identified by the embedded motion header in the preceding view. Remove freed slots, install replacements and apply survivor movement. The outer header supplies the new view and tick.
- Quantize baseline yaw once, using `round((yaw_mrad mod 6283) * 256 / 6283) mod 256` with Euclidean remainder. Hero flags are moving in bit 0, aboard in bit 1 and surface in bits 2 through 7. A dynamic actor uses bit 0 for alive.
- Acknowledge only a successfully reconstructed state. Retain the acknowledged frames used as references. Reject wrong-view, invalid, stale or incomplete data. Compare tick and steering serials with unsigned wrapping distance in `1..=0x7fff_ffff`. The server retains 32 sent frames and rebases after a five-tick gap, a view reset, warp, content change or unrepresentable signed offset. Two consecutive missed installation deadlines close the connection.

## Unreliable datagrams

Each datagram is one frame without the stream length prefix. The server sends fresh movement at 10 Hz. Steering is coalesced per tick and cleared after three silent ticks.

| Tag | Layout |
| --- | --- |
| `d2` | Client acknowledgement, `u32` view and `u32` applied tick. Total 9 bytes. |
| `d3` | Client steering, same acknowledgement followed by `u32` steering sequence, `i8` direction X, `i8` direction Z. Total 15 bytes. |
| `d1` | Server movement, tag, zero, record count, zero, then four `u32` words for view, tick, base tick and last applied steering sequence. Records follow the 20-byte header. |

A motion record begins with `u8` slot and `u8` change mask. Read present fields in ascending bit order. Bits 0, 1 and 2 carry signed `i16` relative X, Y and Z millimeters. Bit 3 carries the absolute `u8` yaw and bit 4 carries absolute `u8` flags. Copy absent fields from the indicated base. Reject repeated slots, zero or unknown masks, checked-add overflow, missing bases, truncated payloads and trailing bytes. The maximum is 65 records of 10 bytes each plus the header, or 670 bytes.

The [reference decoder](src/delta/tests.rs) covers loss, reordering, wraparound, malformed records and slot changes. The [live plaza load test](tests/backend/quic/egress.rs) samples received UDP bytes including QUIC headers and adds 28 bytes of IPv4 and UDP framing per datagram.

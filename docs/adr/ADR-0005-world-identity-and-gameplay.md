# ADR-0005 - World identity, fitting and personal gameplay

- **Status** Accepted
- **Date** 2026-12-18
- **Task** T-018, Fleet Wave 3B
- **Scope** Continent protocol v4, server room and WebGL2 client

## Context

HTTP and the continent room shared an account store, but each socket created a guest. Fitting needs a stable owner across connections. Peers need public appearances and phrases while each player needs a private satchel and cooldowns. The optimized WASM must fit in 409,600 bytes.

## Decision

The page recovers a signed guest session, selects the newest roster entry and owns the JSON requests. It offers the public WebSocket subprotocol `world.v4` followed by a `session.` token. The upgrade verifies the signature and expiry and echoes only the public protocol. A request without any subprotocol still creates an independent guest. A failed credential returns HTTP 401. Only one socket owns a character. A new verified join replaces its previous connection.

The server resolves the signed owner's roster entry and ignores client overrides on resume. The six playable class IDs are 0, 1, 2, 3, 4 and 6. Saved catalog orders 5 and 7 use the Aegiswarden rig until a playable order is saved. The client previews locally. Save sends a character PUT and then a sequenced `SetAppearance` with the returned record. Both paths use the same ownership check and durable edit. An identical second write reuses the saved character. The actor updates the ECS after persistence succeeds.

The 10 Hz room holds both ledgers. Welcome and each snapshot include the viewer's counts and 12 readiness bits. The room intersects unexpired emotes with that viewer's visible players. The client predicts motion and plays award cues on server confirmation. Combat v1 and six-byte delta motion records keep their existing formats.

The kernel owns the existing catalog defaults and 672 bytes of sRGB swatches. Auth re-exports them. New hero materials carry named dye zones. The two starter rigs share materials with the terrain, so upload maps their baked colors to four vertex zones. The hair control colors the helmet plume or hood. The localization build packs keys once and indexes the five translations by UTF-8 byte offset.

## Consequences

- Names and appearances survive a server restart with the same account data and signing key. Satchels, personal respawns and phrases last for the room's lifetime. Respawns take 300 ticks, phrase cooldowns take 20 ticks and bubbles last 50 ticks.
- Production needs TLS, a private `SESSION_SECRET` and redaction of the WebSocket protocol header from logs. A local storage restriction limits the session to the current tab.
- Google sign-in starts through the existing PKCE endpoint. Deployment must configure `GOOGLE_CLIENT_ID` and `GOOGLE_REDIRECT_URI` and supply the callback that completes the exchange.
- The byte limit applies to the raw optimized WASM. The build compares bytes directly. The verification receipt checks every deployed GLB against its source.

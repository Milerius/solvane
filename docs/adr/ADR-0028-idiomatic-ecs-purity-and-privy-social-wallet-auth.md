# ADR-0028: Idiomatic Bevy 0.20 ECS Purity & Ankama-Launcher / Privy Social + Wallet Auth

- **Status:** Accepted architecture for initial public launch readiness
- **Date:** 2026-12-20
- **Scope:** Full Bevy 0.20.1 ECS entity purity across `sim-core` and `client-web`, plus launch-grade multi-provider social login, Privy (`privy.io`) ES256 JWKS verification, and invisible embedded blockchain wallet binding (`ADR-0014` & `ADR-0020` bridge).

## 1. Idiomatic Bevy 0.20.1 ECS Purity (Launch Standard)

To ensure clean ownership, parallel system scalability, and zero god-resources at public launch, eliminate the final two hybrid `Resource`-backed actor collections:

### 1.1 Client Render Actors (`crates/client-web`)
Promote remote peers, Dawnbreak residents, and mainland guides out of `PeerRenderStore` fixed arrays into spawned Bevy `Entity`s with small, orthogonal Components (`<= 14` fields each):
- `RemotePeer { char_id: CharId, appearance: [u8; 12], equipment: [u8; 4] }`
- `ResidentNpc { id: u8, kind: NpcKind }`
- `InterpolatedPose { from: Vec3, goal: Vec3, pos: Vec3, yaw: f32, heading: f32 }`
- `GaitState { phase: f32, weight: f32, stride: f32, walking: bool, run: bool }`
- `LookAtTarget { yaw_offset: f32 }`
- Ordered `ClientSet` systems (`sync_network_entities`, `interpolate_actors`, `step_look_at`, `step_ambient_wildlife`, `extract_render_instances`) query Components cleanly without mutable monolithic store coupling.

### 1.2 Live Room Tactical Battles (`crates/sim-core`)
Promote live active battles inside `CombatWorld` into spawned Bevy `Entity`s so combat systems run natively inside `SimSet::Combat`:
- `BattleEntity`: `BattleMeta { id, board_id, phase, turn, challenge_id }`, `BattleGrid { ... }`, `BattleTimeline { order, active }`
- `CombatantEntity`: `InBattle(Entity)`, `CombatantIdentity`, `CombatantVitals`, `CombatantCell`, `CombatantFacing`, `CombatantStates`, `CombatantDeck`
- Keeps full determinism (`BTreeMap`/sorted entity keys for tie-breaking), zero RNG drift, and `<= 768 KiB` WASM discipline.

## 2. Ankama-Launcher Style Multi-Provider Login & Privy (`privy.io`) Auth

### 2.1 Player-Facing Login & Account Creation UX
Match the clarity and low friction of Ankama Launcher + modern Web3 onboarding:
1. **Primary Card (Midnight Teal & Gilded Ink over live 3D Solvane backdrop):**
   - Clean `Sign In` / `Create Account` tabs (Email/Username + Password with PBKDF2-HMAC-SHA256 `100,000` iterations).
   - Prominent **Play Instantly as Guest** CTA with zero-friction in-place **Upgrade Account** (preserving characters, inventory, achievements, and earned currency!).
   - **`OR` Social Provider Row (6 Brand Tiles):** **Facebook**, **Google**, **Steam**, **Apple**, **Twitch**, and **Discord**.
   - **Connect Wallet / Privy Passkey Button:** Supports both invisible self-custodial **Privy Embedded Wallets** (auto-provisioned for every social/email player with zero seed-phrase popup) AND external Web3 wallets (`MetaMask`, `Phantom`, `Coinbase`, `WalletConnect`).
2. **In-Game Account & Wallet Drawer (`[ESC]` -> Account & Security):**
   - Shows linked login methods (Google, Discord, Apple, Steam, Email), verified `did:privy:...` identity, bound wallet address (`0x...` / Solana pubkey) with 1-click copy, and 1-click **Link Additional Provider** or **Upgrade Guest**.

### 2.2 Strict Rust Server Verification (`crates/auth`, `crates/server-db`, `crates/server-zone`)
- **Zero Client Trust:** The Rust server NEVER accepts an unsigned email, wallet address, or provider claim from the browser.
- **Privy ES256 JWKS Verifier:**
  - Configured via `PRIVY_APP_ID` and `PRIVY_APP_SECRET` (optional `PRIVY_JWKS_URL` override, defaulting to `https://auth.privy.io/api/v1/apps/<app_id>/jwks.json`).
  - Strictly pins JWT algorithm to **`ES256`** (ECDSA P-256 + SHA-256), rejects `none`/`HS256`/other `alg` headers, checks `iss == "privy.io"`, checks `aud == PRIVY_APP_ID`, checks `exp`/`nbf`, and caches JWKS public keys in memory with automatic refresh on unknown `kid`.
  - Treats verified `sub` (`did:privy:...`) as the canonical external identity key and binds linked social providers + embedded/external wallet address cleanly.
- **SQLite WAL Schema (`crates/server-db`):**
  - Idempotent table `account_identities (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL, provider TEXT NOT NULL, external_subject TEXT NOT NULL, email TEXT, wallet_address TEXT, display_label TEXT, linked_at INTEGER NOT NULL, UNIQUE(provider, external_subject))`.
  - Unique partial index on `(wallet_address)` where non-null so one wallet maps cleanly to one Solvane account (preventing duplicate claim exploits when `ADR-0020` on-chain settlement activates!).
- **HTTP Endpoints:**
  - `GET /api/auth/providers`: Returns enabled providers (`password`, `guest`, `privy`, `google`, `apple`, `discord`, `twitch`, `steam`, `facebook`, `wallet`), `privy_app_id` (public client ID only, never secret!), and `dev_mode` flag.
  - `POST /api/auth/privy`: Verifies `{ access_token, identity_token?, guest_upgrade? }` via pinned `ES256` JWKS -> creates/loads Solvane account (or upgrades active guest account atomically!) -> returns standard Solvane signed `session_epoch` token + account & wallet summary.
  - `POST /api/auth/provider/link`: Links an additional social provider or verified wallet to an authenticated account atomically inside `DbReactor`.
  - **Local Dev Mode (`DEV_AUTH_PROVIDERS=1`, strictly disabled when `PRIVY_APP_ID` is set or `SOLVANE_ENV=prod`):** Allows deterministic end-to-end local testing of all 6 social buttons, Privy embedded wallet provisioning, and Guest -> Social/Wallet upgrade without requiring live OAuth secrets on localhost!

## 3. Security & Blockchain Readiness (`ADR-0020` Bridge)
- `session_epoch` revocation immediately invalidates both HTTP and `/ws/world` tokens upon logout or security reset.
- Every wallet address stored in `account_identities` is verified via Privy ES256 JWT or EIP-191 / SIWE nonce signature (never raw client-supplied strings), ready to anchor Solvane's future on-chain token & marketplace settlement rail (`ADR-0020`).
- Zero extra WASM weight: the entire Auth UI & Privy browser bridge runs in modular ES JavaScript (`crates/client-web/static/js/ui/auth.js` + `static/js/auth/privy.js`).

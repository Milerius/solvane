# ADR-0020: Dual-Currency Economy, Anti-Bot Trade Gate, and On-Chain Settlement Rail

- **Status:** Proposed (Deferred until Post-Act I Gameplay & Content Milestones)
- **Date:** 2026-12-19
- **Context Inputs:** Clean-room benchmark of live browser isometric crypto-MMOs (including Kintara's `Gold` + `$KINS` player-to-player market model), IT Hare single-writer DB architecture (`ADR-0018`), and Solvane's formal verification stack (`Stateright`, `Kani`, `Lean 4`).

## 1. Context & Design Goal

Solvane will eventually use a cryptocurrency as its official ecosystem settlement money while remaining a fun-first, mainstream-accessible tactical MMORPG. Many Web3 games fail for three predictable reasons:
1. **Onboarding friction:** Forcing wallet connection before Minute 1 kills conversion for traditional Dofus/Wakfu/tactical RPG players.
2. **Inflationary P2E emissions:** Printing crypto directly for monster kills triggers bot farming and token death spirals.
3. **Duplication exploits:** Real monetary value turns any race condition, retry bug, or trade escrow flaw into catastrophic loss.

## 2. Proposed Architecture (Game-First, Zero-Dupe Ledger)

### 2.1 Zero-Wallet Onboarding, Optional Wallet Upgrade
- New players enter **Dawnbreak Isle** and play Act I freely using **Guest**, **Email/Password**, or **Google OAuth** (`ADR-0014`).
- Linking a non-custodial wallet is an **optional account upgrade** unlocked when a player wants to trade on the open Marketplace or settle on-chain.

### 2.2 Dual-Currency Separation (Zero On-Chain Gameplay Friction)
- **Off-Chain Gameplay Currency (`Sunmarks`):** All combat loot, quest rewards, crafting, NPC merchants, bank unlocks, and routine gameplay run at `0 ms` gas latency inside Solvane's single-writer **IT Hare DB Reactor** (`46,066 writes/s`, `ADR-0018`).
- **On-Chain Ecosystem Token (`Solvane Token`, TBD ticker):** Never printed as unlimited monster-kill emissions. Instead, players who earn `Sunmarks` through gameplay, crafting, and dungeons can list `Sunmarks` or eligible crafted items on the **Player-to-Player Marketplace** settled in the official token (`95%` seller / `5%` protocol treasury split, with optional fee discounts for verified long-term holders).

### 2.3 Anti-Sybil & Anti-Bot Protection
- **Play-Free, Trade-Verified Tier:** Unverified/free accounts can play Act I cleanly without friction, **but are trade-locked and Marketplace-sell-locked** until meeting an anti-sybil verification threshold (account milestone + verified wallet hold window, e.g., `24 hours`).
- **No Pay-to-Win Gambling:** All token and `Sunmarks` sinks remain authentic MMORPG sinks (Marketplace `5%` split, bank/storage expansion, cosmetic couture dyes/auras/mounts, Sanctuary/Guild Hall upkeep, Tally Altar resonance customization) keeping tactical combat 100% skill-first.

### 2.4 Formal Zero-Dupe Verification Requirement
Before enabling any live on-chain deposit, withdrawal, P2P Trade Escrow, or Marketplace settlement:
1. Every balance mutation uses an **idempotent client/chain transaction receipt** committed atomically inside the single-writer DB Reactor (`ADR-0018`).
2. **Kani** + **Stateright** (`trade_and_auction_escrow`) + **Lean 4 / `cargo-anneal`** must prove strict **supply conservation** (zero negative balances, zero double-credit on retry/disconnect, zero escrow leakage on cancel/crash).
3. Full security audit (`security-audit` skill) gates any mainnet bridge release.

## 3. Priority & Sequencing

This ADR is intentionally **parked behind core game quality**:
1. First ship **Playable Dawnbreak Isle + Act I ("The First Chime" through "Belfry of the Bell-Archon")**, **ADR-0019 Phase B/C Combat Depth** (Facing, 4-Archetype AI, In-Fight Challenges, Bell-Archon Boss), and **Data-Driven Content Registries**.
2. Activate `ADR-0020` implementation in Milestone M4 once the core game loop, professions, and P2P economy are genuinely fun on their own merits.

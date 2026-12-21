# Wakfu-Inspired RPG Systems Bible

Canonical design reference for characteristics, integer combat formulas, 8-Order elemental coherence, Stasis dungeons, Croupier loot, Colored Socket Enchantment & Sublimations, and living ecosystem crafting across **Valdoria**, **Solmere**, and **Aethelwood**.

See the formatted interactive artifact copy at `WAKFU_RPG_SYSTEMS_BIBLE.md` or read the canonical spec below.

## 1. The Five Characteristic Categories (Level 1 to 200)
- **Aptitude cycle:** 1 point per level cycling `Intelligence -> Strength -> Agility -> Chance`, plus **Major Points** at Lv 25, 75, 125, 175.
- **Intelligence (50 cap):** Elemental Resistance (+10 flat res, max 10), % HP (+4%), Barrier (+half level flat mitigation post-res, max 10), % Heals Received (+6%, max 5), % Armor Given/Received (+4%, max 10).
- **Strength (50 cap):** Elemental Mastery (+5 all 4), Melee Mastery (1-2 cells, +8, max 20), Distance Mastery (3+ cells, +8, max 20), Single-Target Mastery (+8, max 20), Area Mastery (+8, max 20).
- **Agility (50 cap):** Lock (+6), Dodge (+6), Lock & Dodge (+4 each), Initiative (+4, max 20), Force of Will (+1 AP/MP removal & resist, max 20).
- **Chance (50 cap):** Critical Hit (+1%, max 20), Block (+1%, max 20, -20% dmg on proc), Critical Mastery (+4), Rear Mastery (+6), Berserk Mastery (+8 at `<= 50% HP`), Healing Mastery (+6), Crit/Rear Resistance (+4, max 20).
- **Major (4 cap):** `+1 AP`, `+1 MP & +20 Mastery`, `+1 Range & +40 Mastery`, `+2 LP & +2 Control`, `+10% Damage Inflicted`, `+50 Elemental Resistance`, `+10% Indirect Damage`.
- **Build Pages:** Unlimited saved presets (Aptitudes + 12-Spell Deck + 6 Passives + Gear) swappable free at any Guild Shrine.

## 2. Exact Integer Combat Formulas (`crates/sim-math`)
- **Facing Multipliers:** Front `1.00x`, Side `1.10x`, Rear `1.25x` (+ Rear Mastery minus Rear Resist; indirect effects ignore facing).
- **Damage Formula (basis points `10_000 = 1.00x`):**
  `Final = max(0, floor(Base * Crit(1.25) * (1 + (Elem + MatchingSecondary)/100) * (1 + %DI) * Orient * Block(0.80) * (1 - Res%)) - Barrier)`
- **Resistance Curve:** `Res% = 1 - 0.8^(FlatRes / 100)` via exact integer LUT, hard-capped at `85%` for players; debuffs capped at `-200` flat res.
- **Armor & Barrier:** Armor absorbs before HP (hard player cap `50% MaxHP`); Barrier subtracts flat post-mitigation damage.
- **Lock & Dodge:** `PenaltyRatio = clamp((TotalLock - Dodge) / (TotalLock + Dodge), 0, 1)`; escaping via enemy rear cuts Lock by `40%`, side by `20%`.

## 3. Resources, Decks & 8-Order Elemental Synergy
- **Resources:** `6 -> 12 AP` (hard cap 12), `3 -> 6 MP` (hard cap 6), `6 -> 10 LP` (Ley Points, regenerated uniquely by each Order's core mechanic).
- **Deck:** 15 Elemental Spells (3 branches x 5) + 5 Order Actives + 12 Passives -> bring **12 Active Spells + 6 Passives** into combat.
- **4 Elements & Shared States:**
  - `Stone` (Valdoria): `Brittle` (stacking 1..3, boosts collision & cracks flat res)
  - `Tide` (Solmere): `Soaked` (heals bounce 25% to adjacent allies; Gale consumes for +1 push/pull or -1 MP)
  - `Ember` (Shrines/Sun-Dials): `Kindled` (burn + cross-AoE Cinder Burst when struck by Stone or Gale)
  - `Gale` (Aethelwood): `Unmoored` (+1 forced displacement cell & -15% Lock)
- **8 Orders:**
  - `0 Aegiswarden` (Stone/Ember/Tide, LP on Bank-Shot collision)
  - `1 Riftweaver` (Gale/Tide/Ember, LP on portal crossing)
  - `2 Hearthdruid` (Tide/Ember/Stone, LP when ally eats Cauldron serving)
  - `3 Golemsmith` (Stone/Gale/Ember, LP when Cairn flanks opposite)
  - `4 Briarhex` (Stone/Tide/Gale, LP when foe triggers Dry Glyph)
  - `5 Chronoseer` (Ember/Tide/Gale, LP when Eclipse Echo hits 2+ targets)
  - `6 Galeblade` (Gale/Ember/Tide, LP when spending Corner-Thread from rear)
  - `7 Oathbroker` (Tide/Ember/Stone, LP when foe pays Covenant Toll)

## 4. Stasis Dungeons, Modulated Levels & Wakfu Loot Loop
- **3-Room Tactical Dungeons** per region (2 mechanic rooms + 1 Boss puzzle room).
- **Stasis 1..10:** Scales enemy stats, extra Boss phases (`Stasis 3+`), drop rates, rarity rolls, and Boss Token yields.
- **Modulated Level:** Scale down to a dungeon's native bracket using saved Build Pages for `+50%` Boss Tokens and monthly leaderboard ranking.
- **4-Layer Loot & Anti-Frustration System:**
  1. Per-player direct drops (`BaseRate * (1 + PP/100) * StasisMult * (1 + ChallengeBonus)`), rarities `Common -> Rare -> Mythical -> Legendary`.
  2. Two optional **In-Fight Challenges** per boss (`+35%..+60%` drop & XP).
  3. **Guaranteed Boss Tokens + Regional Croupier** machine outside every dungeon to deterministically purchase set gear, boss materials, Sublimation scrolls, and Relic Fragments.
  4. **100 Relic Fragments** deterministically craft the region's iconic Relic + physical 3D **Boss Treasure Coffer** reveal on clear.

## 5. Equipment, Colored Sockets, Shards, Sublimations & Living Ecosystem
- **10 Slots + 1 Epic / 1 Relic Cap:** `Helm`, `Cloak`, `Amulet`, `Shoulders`, `Breastplate`, `Belt`, `Boots`, `Ring 1`, `Ring 2`, `Weapon` (+ `Companion` for solo/duo PvE).
- **Enchantment:** `1..4` sockets (`Red` Offense, `Green` Defense, `Blue` Utility/Tempo, `White` Wildcard). Recycle unwanted drops into **Magic Shards** to level sockets, reroll colors, or craft rarity upgrades while preserving socket colors.
- **Sublimations:** Pattern-matched 3-socket color runewords (e.g. `Red -> Blue -> Green`) plus `1` Epic Sublimation and `1` Relic Sublimation.
- **Living Ecosystem:** 5 Gathering + 5 Crafting professions; planting seeds maintains regional Golden Balance for zone-wide Sanctuary Blessings.

# Wakfu Characteristics, Major Points & Gilded Atelier UI/UX Deep Dive

**Solvane | Characteristics, Mastery & Major-Milestone Architecture | 23 December 2026 | Clean-Room REA Study**

## Executive Decision Summary

Solvane should replace its single-pool `<select id="attribute">` dropdown sheet with a **5-Pillar Characteristics & Bell-Toll Major Point Architecture** built directly on Solvane's existing 4-Element POC Mastery (`Solar`, `Tide`, `Gale`, `Root`), paired with a **2-Column Gilded Atelier Split Sheet** featuring direct inline steppers, **5-Point Resonance Breakpoint Pips**, live orb/bar delta previews, atomic `Validate / Undo` staging, and free out-of-combat respec.

| Dimension | Live Wakfu 1.90 Finding (Measured) | Solvane Current Baseline | Proposed Solvane Wave 39 Design |
|---|---|---|---|
| Point structure | 5 separated pools (`Intelligence`, `Strength`, `Agility`, `Fortune`, `Major`); 62 pts/core pool (Lv 245), 5 Major pts | 1 flat `unspent_points` pool (`5`/lv); all stats compete against offense | 5 separated pools (`Fortitude`, `Ways & Mastery`, `Tempo`, `Craft`, `Bell-Toll Major`); zero offense-only trap |
| Major milestones | `5` Major points at exact Lv `25, 75, 125, 175, 225`; 9 options, every option strictly `MAX 1` | None (no Major point system) | `5` **Bell-Toll Major Points** at Lv `10, 25, 45, 100, 160` (`8` options, `MAX 1`) + **Every-5-Points Resonance Capstones** inside every core stat |
| Elemental vs secondary mastery | Live 1.90 removed Single-Target & Area Mastery; uses `Elemental (+5)` + `Melee/Distance (+8, max 40)` + `Flat HP (+20)` | Order-native `Solar/Tide/Gale/Root` (`+2%/pt`, cap `50`), capped `150%` total | Keep Solvane's 4-Way POC Mastery (`+3%/pt` + 5-pt Resonance spikes) + `Harmonic` (all 4) + `Melee/Distance` + `Rear/Crit/Heal/Berserk` |
| Resistance math | `mult = max(0.10, ceil_2dp(0.8^(R/100)))` (90% cap; `+100` flat res = constant `+25%` EHP) | Linear `%` clamped `-50..=75%` (`sim_math::apply_elemental_resist`) | Keep integer `%` clamp `-50..=75%` in Act I-II (with optional LUT flat-res curve ready for `sim-math` Kani/Lean) |
| Allocation UI/UX | Two-column category grid (`cTl`, `1120x824`), inline `[-]`/`input`/`[+]` (`Click=1`, `Shift=10`, `Alt=Max`), `Save / Discard / Reset` | Narrow `356x654` column with single `<select>` dropdown, instant irreversible network write per click, no undo or restat | `780x654` Gilded Atelier 2-column split (collapsible to `384x660` field compact), 5 Pillar tabs, inline `[-] [+] [+5]`, diamond 5-pt pips, atomic `Validate / Undo / Free Restat` |
| WASM & code budget | Desktop JVM / Unity clients | `<= 768 KiB` WASM, `<= 450` lines/JS file, `<= 500` lines/Rust file | `0` added WASM bytes; modular `sim-math/src/aptitudes.rs` (~220 LOC) + JS/CSS modules all `< 300` LOC |

---

## 1. Evidence Register & Clean-Room Verification Method

All observations were gathered read-only from locally installed game archives using REA (`/Users/s/orca/projects/rea`, v7.1.0) domain readers (`unityfsFormat.ts`, `zipEndOfCentralDirectory.ts`) and read-only in-memory binary table parsing. Zero proprietary images, sprites, fonts, decompiled source code, or localized text strings were copied into `/Users/s/orca/projects/Gaming`. No game executable was launched.

### 1.1 REA 7.1.0 Container Verification Receipt

Executed via Node `v22.22.0` against REA `src/domain/zipEndOfCentralDirectory.ts` and `src/domain/unityfsFormat.ts` on 23 December 2026:

| Ref | Local Archive (Read-Only) | File Bytes | REA 7.1.0 Verified Container Facts | Role in Study |
|---|---|---:|---|---|
| W1 | `wakfu/contents/bdata/136.jar` | 790 | Single-volume ZIP, 1 entry, CD 66 B @ 702 | `FIXED_ABILITY_CATEGORY` (`ver=1444`, 5 categories, exact level tables) |
| W2 | `wakfu/contents/bdata/135.jar` | 989 | Single-volume ZIP, 1 entry, CD 66 B @ 901 | `ABILITY` (`ver=1444`, 31 aptitude bonus definitions & hard caps) |
| W3 | `wakfu/contents/bdata/68.jar` | 19,817,557 | Single-volume ZIP, 1 entry, CD 65 B @ 19,817,470 | `STATIC_EFFECT` (`ver=1444`, 180,774 rows, per-point params & actions) |
| W4 | `wakfu/contents/bdata/29.jar` | 755,355 | Single-volume ZIP, 1 entry, CD 65 B @ 755,268 | `EFFECT_GROUP` (`ver=1444`, 34,272 rows, compound Major/Barrier effects) |
| W5 | `wakfu/contents/i18n/i18n_en.jar` | 5,658,208 | Single-volume ZIP, 2 entries, CD 160 B @ 5,658,026 | Semantic ID cross-check in memory (types `146`, `147`, `10`, `33`, `156`) |
| W6 | `wakfu/contents/gui_jar/gui.jar` | 729,719,492 | Single-volume ZIP, 22,940 entries, CD 1,721,314 B | `icons/aptitudes/` (29 pictograms, all `22x22` TGA) |
| W7 | `wakfu/lib/wakfu-client.jar` | 33,647,016 | Single-volume ZIP, 19,460 entries, CD 1,085,545 B | Structural metadata for `cRJ` sheet, `cTl` build UI, `feJ` combat math |
| W8 | `wakfu/themes/theme_Ymoka_Nightflow/` | XML tree | Theme v2.0 targeting Wakfu `1.90`, 208 color tokens | Luminance/contrast and stat-color hierarchy tokens |
| D1 | `dofus/.../uielements_assets_all.bundle` | 17,694,665 | UnityFS v8, complete, `declared==size`, flags `579`, aligned | `characterSheetUi`, `StatBoostUi`, `StatBoostItem`, `StatFloorsTooltip` |
| D2 | `dofus/.../tss_assets_all.bundle` | 2,130,060 | UnityFS v8, complete, `declared==size`, flags `579`, aligned | Secondary theme contrast benchmark (`Base Y = 0.01342`) |
| D3 | `dofus/.../data_assets_characteristiccategoriesdataroot.asset.bundle` | 1,527 | UnityFS v8, complete, `declared==size`, flags `579`, aligned | Category grouping metadata (`CharacteristicCategoryData`) |
| D4 | `dofus/.../data_assets_characteristicsdataroot.asset.bundle` | 3,757 | UnityFS v8, complete, `declared==size`, flags `579`, aligned | Characteristic schema metadata (`upgradable`, `scaleFormulaId`, `order`) |

Every binary record decoded from W1, W2, W3, and W4 passed exact byte-length validation (`cursor == entry_offset + entry_size`) with zero truncated or skipped records.

---

## 2. Wakfu 1.90 Exact Characteristics, Aptitudes & Major Points Findings

### 2.1 Level-Up Point Rotation Cadence (`bdata/136.jar`, `ver=1444`)

Wakfu completely eliminates the classic RPG dilemma of "dump every point into damage or fall behind" by splitting progression into **5 mutually exclusive point pools**. Every level from Lv 2 through Lv 245 grants a point into a deterministic category schedule:

| Category ID | Category | Total Pts (Lv 245) | Pts at Lv 200 | Activation Level Cadence | Notes from Live `136.bin` |
|---:|---|---:|---:|---|---|
| 2 | Intelligence | 62 | 50 | `2, 6, 10, 14, ... 226, 230, 231, 235, 239, 243` | Strict `+4` cycle (`4k+2`); Lv 230 grants a legacy-cap bonus pt |
| 3 | Strength | 62 | 50 | `3, 7, 11, 15, ... 227, 230, 232, 236, 240, 244` | Strict `+4` cycle (`4k+3`); extra pt at Lv 230 |
| 4 | Agility | 62 | 50 | `4, 8, 12, 16, ... 228, 230, 233, 237, 241, 245` | Strict `+4` cycle (`4k+4`); extra pt at Lv 230 |
| 5 | Fortune (Chance) | 62 | 49 | `5, 9, 13, 17, ... 229, 230, 234, 238, 242, 245` | Strict `+4` cycle (`4k+5`); extra pt at Lv 230 |
| 6 | **Major** | **5** | **4** | **`25, 75, 125, 175, 225`** | Exact 50-level stride starting at Lv 25 (`50k + 25`) |

**Key structural takeaway:** Up to Lv 200, a player earns `199` core points (`50 / 50 / 50 / 49`) plus `4` Major points. Because the budget per category is a pure deterministic function of character level (`eUT.dB(level)`), Wakfu's Modulated Level system can clamp a character down to any dungeon bracket (e.g., Lv 50 or Lv 80) and compute the exact legal point budget per category with zero manual bookkeeping.

### 2.2 Complete Live Wakfu 1.90 Aptitude Table (`bdata/135.jar` + `68.jar` + `29.jar`)

#### Category 2: Intelligence (Survivability & Defensive Economy)

| Bonus ID | Stat Line | Per-Point Gain | Hard Cap | Max Investment Bonus | Verified Effect / Group |
|---:|---|---|---:|---|---|
| 1 | `% Health Points` | `+4%` Max HP | Uncapped | Scales with all remaining pts | `action=986`, param `4.0` |
| 16 | `Elemental Resistance` | `+10` flat Elem. Res | `10` pts | `+100` flat res (`+25%` EHP) | `action=80`, param `10.0` |
| 17 | `Barrier` | `+1` hit/turn reduced by `50%` of Lv | `10` pts | Up to `10` hits/turn `-floor(Lv/2)` | Group `165201` (`action=999`, `50.0`) |
| 27 | `% Heals Received` | `+6%` Heals Received | `5` pts | `+30%` Heals Received | Group `136594` (state `3205`, `6.0`) |
| 36 | `% Armor Health Points` | `+4%` Max HP starting Armor | `10` pts | `+40%` Max HP starting Armor | Group `303745` (`action=1047`, `0.04`) |

#### Category 3: Strength (Primary Damage & Flat Vitality)

| Bonus ID | Stat Line | Per-Point Gain | Hard Cap | Max Investment Bonus | Verified Effect |
|---:|---|---|---:|---|---|
| 23 | `Elemental Mastery` | `+5` All 4 Elem. Mastery | Uncapped | Linear overflow sink | `action=120`, param `5.0` |
| 26 | `Melee Mastery` (`1-2` cells) | `+8` Melee Mastery | `40` pts | `+320` Melee Mastery | `action=1052`, param `8.0` |
| 30 | `Distance Mastery` (`3+` cells) | `+8` Distance Mastery | `40` pts | `+320` Distance Mastery | `action=1053`, param `8.0` |
| 31 | `Health Points` | `+20` flat HP | Uncapped | Flat HP alternative sink | `action=20`, param `20.0` |

**Important live-build correction vs older wikis:** Binary IDs `#24` and `#25` (formerly Single-Target Mastery and Area Mastery) remain only as empty tombstones in `136.bin` and are completely removed from `135.bin` (confirmed by help record `156.163`). Wakfu simplified Strength to two spatial distance axes (`Melee` vs `Distance`, raised from cap `20` to `40`), universal `Elemental Mastery` (`+5`), and uncapped flat `HP` (`+20`) to stop excessive gear fragmentation.

#### Category 4: Agility (Board Control & Turn Order)

| Bonus ID | Stat Line | Per-Point Gain | Hard Cap | Max Investment Bonus | Verified Effect / Group |
|---:|---|---|---:|---|---|
| 18 | `Lock` | `+6` Lock | Uncapped | Pure tanking sink | `action=173`, param `6.0` |
| 19 | `Dodge` | `+6` Dodge | Uncapped | Pure kiting sink | `action=175`, param `6.0` |
| 20 | `Initiative` | `+4` Initiative | `20` pts | `+80` Initiative | `action=171`, param `4.0` |
| 21 | `Lock and Dodge` | `+4` Lock & `+4` Dodge | Uncapped | `8` total rating vs `6` single | Group `136470` (`173` + `175`) |
| 37 | `Force of Will` | `+1` Force of Will | `20` pts | `+20` AP/MP removal & resist | `action=177`, param `1.0` |

*(Tombstoned IDs `#32` and `#33` are absent from `135.bin`.)*

#### Category 5: Fortune / Chance (Burst, Sustain & Situational Mastery)

| Bonus ID | Stat Line | Per-Point Gain | Hard Cap | Max Investment Bonus | Verified Effect |
|---:|---|---|---:|---|---|
| 9 | `% Critical Hit` | `+1%` Crit Chance (`1.25x` dmg) | `20` pts | `+20%` Crit Chance | `action=150`, param `1.0` |
| 10 | `% Block` | `+1%` Block Chance (`-20%` dmg) | `20` pts | `+20%` Block Chance | `action=875`, param `1.0` |
| 11 | `Critical Mastery` | `+4` Critical Mastery | Uncapped | Scales on crit strikes | `action=149`, param `4.0` |
| 12 | `Rear Mastery` | `+6` Rear Mastery | Uncapped | Stacks on rear `1.25x` hits | `action=180`, param `6.0` |
| 13 | `Berserk Mastery` (`HP < 50%`) | `+8` Berserk Mastery | Uncapped | Highest conditional rate | `action=1055`, param `8.0` |
| 14 | `Healing Mastery` | `+6` Healing Mastery | Uncapped | Scales outgoing heals | `action=26`, param `6.0` |
| 15 | `Rear Resistance` | `+4` flat Rear Res | `20` pts | `+80` flat Rear Res | `action=71`, param `4.0` |
| 34 | `Critical Resistance` | `+4` flat Crit Res | `20` pts | `+80` flat Crit Res | `action=988`, param `4.0` |

#### Category 6: Major ("Majeur", `Lv 25, 75, 125, 175, 225`, ALL Strictly `MAX 1`)

| Bonus ID | Major Option | Exact Effect (Verified Live 1.90) | Cap | Build Archetype Served |
|---:|---|---|---:|---|
| 2 | `Action Points` | `+1 AP` | `1` | Universal core rotation expander (taken first by ~95% of builds) |
| 3 | `Movement Points and Damage` | `+1 MP` & `+20` Elemental Mastery | `1` | Melee gap-closing, kiting, backstab positioning |
| 4 | `Range and Damage` | `+1 Range` & `+40` Elemental Mastery | `1` | Long-range casters, diagonal/line-of-sight reach |
| 5 | `Wakfu Points` | `+2 WP` (note: Control removed in 1.90) | `1` | High-burst WP spenders and combo-loop classes |
| 6 | `% Armor Given` | `+20%` Armor Given | `1` | Shield supports, wardens, front-line protectors |
| 8 | `% Damage Inflicted` | `+10%` Final Damage Inflicted | `1` | Multiplicative late-game carry amplifier |
| 35 | `Elemental Resistance` | `+50` flat Elemental Resistance | `1` | Front-line tanks and high-Stasis dungeon survival |
| 38 | `% Heals Performed` | `+10%` Final Heals Performed | `1` | Dedicated healers and sustain supports |
| 39 | `% Indirect Damage` | `+10%` Indirect Damage & `+40` Elem. Mastery | `1` | DoT, poison, trap, glyph, and reaction builds (penetrates Armor/Block) |

### 2.3 Why Wakfu's Major System Avoids Runaway Power Creep

1. **Strict `MAX 1` Mutual Exclusion:** No player can ever stack `+5 AP` or `+5 MP`. By Lv 175-225, a character selects `4` to `5` distinct orthogonal axes (typically `AP`, `MP`, then `Range` or `WP`, then `%DI` or `Resistance` or `Heals/Armor/Indirect`). Every single Major point transforms how the hero plays rather than linearly inflating one number.
2. **Bundled Hybrid Incentives:** Wakfu attaches `+20` Elemental Mastery to `+1 MP` and `+40` Elemental Mastery to `+1 Range` and `+10% Indirect Damage` so utility and niche Majors never feel weak next to raw `+1 AP` or `+10% Damage Inflicted`.
3. **Exponentially Diminishing Flat Resistance (`feJ.class`):** Verified directly in `feJ.ac(int res)`:
   $$\text{DamageMult}(R) = \max\!\left(0.10,\; \text{ceil}_{0.01}\!\left(0.8^{\,R / 100}\right)\right)$$
   Every `+100` flat resistance multiplies incoming damage by `0.80`, producing a constant `+25%` Effective HP gain regardless of current resistance and clamping at `90%` damage reduction (`0.10` multiplier at `R >= 1032`). This eliminates the classic linear-percentage asymptote where going from `70%` to `80%` resistance gives `+50%` EHP while `0%` to `10%` gives only `+11%`.
4. **Damage Inflicted Floor (`feJ.fWe`):** Final `% Damage Inflicted` is clamped below at `-50%` (`max(-50, net_DI)`), preventing stacked enemy debuffs from zeroing or inverting outgoing strikes.
5. **Additive Mastery Pool (`feJ.fWj`):** Elemental Mastery, specific element mastery, and every matching conditional mastery (`Melee`, `Distance`, `Critical`, `Rear`, `Berserk`, `Healing`) sum linearly inside one additive bucket `(1 + TotalMastery / 100)` before multiplying by Facing (`1.00 / 1.10 / 1.25`), Final `%DI`, and Resistance.

---

## 3. Solvane Baseline Audit & Current Gaps

Inspecting Solvane's live implementation across `crates/auth/src/stats.rs`, `crates/auth/src/store/progression.rs`, `crates/server-db/src/builds.rs`, `crates/sim-math/src/lib.rs`, `crates/sim-math/src/combat.rs`, `crates/sim-core/src/world/combat/units.rs`, `crates/client-web/static/js/ui/characteristics.js`, `crates/client-web/static/js/ui/character.js`, `crates/client-web/static/css/characteristics.css`, and `crates/client-web/static/js/templates/atelier.js` reveals the exact current baseline:

1. **Current Progression Curve (`progression.rs:91-95`):** Every level-up awards `5` undifferentiated `unspent_points` and `+12` base HP (`140 + 12 * (level - 1)`).
2. **Current Stat Allocation (`builds.rs:404-439`, `stats.rs:121-160`):**
   - `Vitality`: `+5` flat HP/pt (uncapped)
   - `Initiative`: `+3` Initiative/pt (cap `20` pts = `+60`, stored separately in `character_builds.initiative`)
   - `Lock` / `Dodge`: `+2`/pt (cap `20` pts each = `+40`)
   - `Solar` / `Tide` / `Gale` / `Root`: `+2%`/pt (cap `50` pts each = `+100%`; 1 Way blocked per Order: Aegiswarden blocks Tide, Riftweaver/Galeblade block Root, Hearthdruid/Golemsmith/Briarhex block Gale)
   - `Power`: legacy read-only (`+1%` damage, rejected on live write, previously refunded via `builds.rs:74-75`)
3. **Current Hard Caps (`builds.rs:303-317`, `units.rs:225-227`):** `AP <= 10`, `MP <= 6`, `damage_pct <= 50`, each elemental mastery `<= 150`, elemental resist `-50..=75%`.
4. **Why the Current System Under-Delivers:**
   - **Flat pool offense trap:** Players spend every point into their primary Way until cap `50` (`+100%`), ignoring Lock, Dodge, Initiative, and Vitality until forced.
   - **Zero milestone spikes:** Spending point #1 and point #50 feel identical (`+2%` flat drip). There are no Major Points (`+1 AP`, `+1 MP`, `+1 Range`, `+2 LP`, `+10% Final Damage`) and no 5-point breakpoint spikes.
   - **Premature mastery ceiling:** Gear + 50 points easily collides with the `150%` elemental mastery cap by Act I-II (`Lv 20-35`).
   - **Clunky UI/UX:** Detailed in Section 5 below.

---

## 4. Tailored Solvane 5-Pillar + 5-Point Resonance + Major Milestone Design

This architecture fuses three strengths tailored directly to Solvane:
1. **Wakfu's 5 separated category pools** so survivability, elemental mastery, board control, precision craft, and Major spikes grow in parallel without cannibalizing each other.
2. **Solvane's POC Elemental Mastery (`Solar`, `Tide`, `Gale`, `Root`)** preserved as the primary offensive identity of each Order (keeping each Order's 3 native Ways + 1 sealed Way).
3. **Dual Power-Spike Cadence ("Every 5 Points = Huge Resonance Capstone" + "Bell-Toll Major Points")** so players feel exhilarating, visible spikes right inside Dawnbreak Isle (`Lv 10-11`), Valdoria (`Lv 20-25`), and Aethelwood (`Lv 45`), scaling smoothly all the way to Chorus Rift (`Lv 200`).

### 4.1 Deterministic Level-to-Pillar Budget Formula (`crates/sim-math`)

Unlike Wakfu's slow Lv 25 first Major and Lv 19 first 5th-point milestone, Solvane accelerates Levels `2..=20` to **2 Core Pillar Points per level** (so players hit their **first 5-Point Resonance Capstones** AND **Major Point #1** at **Level 10**, right before Dawnbreak's *Silent Crypt*), then transitions to Wakfu's steady **1 Core Pillar Point per level** rotation from Levels `21..=200`.

```rust
/// Zero-dependency deterministic budget provable in Kani and Anneal (Lean 4).
pub const fn pillar_budget(level: u16, pillar: Pillar) -> u16 {
    let lv = if level > 200 { 200 } else { level };
    if lv <= 1 {
        return 0;
    }
    let early = if lv <= 20 { lv } else { 20 };
    let late = lv.saturating_sub(20); // 0..=180
    match pillar {
        // Even levels 2..=20 (+10), then 21, 25, 29... (+45) -> 55 at Lv 200
        Pillar::Fortitude => (early / 2) + (late + 3) / 4,
        // Even levels 2..=20 (+10), then 22, 26, 30... (+45) -> 55 at Lv 200
        Pillar::Ways      => (early / 2) + (late + 2) / 4,
        // Odd levels 3..=19 (+9), then 23, 27, 31... (+45) -> 54 at Lv 200
        Pillar::Tempo     => ((early - 1) / 2) + (late + 1) / 4,
        // Odd levels 3..=19 (+9), then 24, 28, 32... (+45) -> 54 at Lv 200
        Pillar::Craft     => ((early - 1) / 2) + late / 4,
        // Bell-Toll Major milestones aligned to Solvane's Zone Ladder
        Pillar::Major     => (lv >= 10) as u16
                           + (lv >= 25) as u16
                           + (lv >= 45) as u16
                           + (lv >= 100) as u16
                           + (lv >= 160) as u16,
    }
}
```

#### Zone-Aligned Milestone Checkpoints

| Solvane Zone Milestone | Hero Level | Fortitude | Ways | Tempo | Craft | Major | Player Feel / Power Spike |
|---|---:|---:|---:|---:|---:|---:|---|
| Dawnbreak Awakening | Lv 1 | 0 | 0 | 0 | 0 | 0 | Clean baseline (`140 HP`, `6 AP`, `3 MP`, `6 LP`) |
| Dawnbreak Mid-Isle | Lv 5 | 2 | 2 | 2 | 2 | 0 | Immediate taste of all 4 pillars |
| **Silent Crypt Threshold** | **Lv 10** | **5** | **5** | 4 | 4 | **1** | **Huge Spike #1:** First 5-pt Fortitude & Ways capstones + **Major #1 (`+1 AP` / etc.)** |
| Dawn-Skiff to Valdoria | Lv 15 | 7 | 7 | 7 | 7 | 1 | Tempo & Craft also hit Rank 5 capstones at Lv 11 |
| **Belfry of the Bell-Archon** | **Lv 20** | **10** | **10** | 9 | 9 | 1 | **Huge Spike #2:** Rank 10 Fortitude & Ways capstones |
| **Valdoria -> Solmere** | **Lv 25** | 12 | 11 | **10** | **10** | **2** | **Huge Spike #3:** Rank 10 Tempo/Craft + **Major #2** |
| Solmere -> Aethelwood | Lv 35 | 14 | 14 | 13 | 12 | 2 | Approaching Rank 15 third resonance tier |
| **Act I Capstone (Aethelwood)** | **Lv 45** | **17** | **16** | **15** | **15** | **3** | **Huge Spike #4:** All 4 pillars hit Rank 15 + **Major #3** |
| **Rimehold Glacier Endgame** | **Lv 100** | 30 | 30 | 29 | 29 | **4** | **Huge Spike #5:** Maxed 20/25 caps + **Major #4** |
| **Chorus Rift Mythic Cap** | **Lv 160 / 200** | 45 / 55 | 45 / 55 | 44 / 54 | 44 / 54 | **5** | **Final Spike #6:** **Major #5** at Lv 160; Lv 200 = `218` core + `5` Major |

### 4.2 Complete 5-Pillar Stat Tables & "Every 5 Points" Resonance Capstones

Every stat line uses pure integer arithmetic: for `pts` points invested, `tiers = min(pts / 5, max_tiers)` computes the exact number of triggered **5-Point Resonance Capstones**. On the UI progress bar, ranks `5`, `10`, `15`, `20`, `25` display glowing diamond milestone pips so the player always sees how close they are to the next burst bonus.

#### Pillar 1: Fortitude (Survivability & Sustain)

| Stat Key | Per-Point Gain | Hard Cap | Every 5 Points Resonance Bonus (Huge Spike) | Total at Rank 5 | Total at Rank 10 |
|---|---|---:|---|---|---|
| `vitality_pct` | `+3%` Max HP | Uncapped | `+25` flat Max HP per 5 pts (up to Rank 20) | `+15% HP, +25 HP` | `+30% HP, +50 HP` |
| `elem_ward` | `+2%` All Elem. Resist | `10` pts | `+5%` bonus All Elem. Resist per 5 pts | `+15% All Resist` | `+30% All Resist` |
| `chime_barrier` | `+1` Barrier charge (`floor(Lv/2)` dmg) | `10` pts | `+4` flat block/charge at 5; `+10` total at 10 | `5 charges, +4/hit` | `10 charges, +10/hit` |
| `aegis_mantle` | `+3%` Max HP starting Shield | `10` pts | `+5%` bonus starting Shield per 5 pts | `20% Max HP Shield` | `40% Max HP Shield` |
| `mend_receive` | `+5%` Heals Received | `5` pts | `+10%` bonus Heals Received at 5 pts | `+35% Heals Received` | (Capped at 5) |

#### Pillar 2: Ways & Mastery (Solvane POC Elemental Core + Spatial Mastery)

Each Order retains its 3 native Elemental Ways (`Solar`, `Tide`, `Gale`, `Root`) and 1 sealed Way (enforced server-side just as `builds.rs:430-432` does today).

| Stat Key | Per-Point Gain | Hard Cap | Every 5 Points Resonance Bonus (Huge Spike) | Total at Rank 5 | Total at Rank 10 / Max |
|---|---|---:|---|---|---|
| `way_solar` | `+3%` Solar Mastery | `25` pts | `+5%` Solar Mastery & `+2%` Solar Resist per 5 pts | `+20% Solar, +2% Res` | `+40% / +100% Solar, +10% Res` |
| `way_tide` | `+3%` Tide Mastery | `25` pts | `+5%` Tide Mastery & `+2%` Tide Resist per 5 pts | `+20% Tide, +2% Res` | `+40% / +100% Tide, +10% Res` |
| `way_gale` | `+3%` Gale Mastery | `25` pts | `+5%` Gale Mastery & `+2%` Gale Resist per 5 pts | `+20% Gale, +2% Res` | `+40% / +100% Gale, +10% Res` |
| `way_root` | `+3%` Root Mastery | `25` pts | `+5%` Root Mastery & `+2%` Root Resist per 5 pts | `+20% Root, +2% Res` | `+40% / +100% Root, +10% Res` |
| `harmonic` | `+2%` All 4 Elements | Uncapped | `+4%` bonus All-Element Mastery per 5 pts (to Rank 25) | `+14% All Ways` | `+28% / +70%` at Rank 25 |
| `melee_mastery` | `+4%` Melee (`1-2` tiles) | `20` pts | `+6%` bonus Melee Mastery per 5 pts | `+26% Melee` | `+52% / +104%` at Rank 20 |
| `dist_mastery` | `+4%` Distance (`3+` tiles) | `20` pts | `+6%` bonus Distance Mastery per 5 pts | `+26% Distance` | `+52% / +104%` at Rank 20 |
| `vigor_hp` | `+15` flat HP | Uncapped | `+20` bonus flat HP per 5 pts (to Rank 20) | `+95 flat HP` | `+190 / +380` at Rank 20 |

*Design Note on Single-Target & Area Mastery:* Following Wakfu 1.90's live data finding (`help.163`, where Single-Target and Area Mastery were removed from `bdata/135`), Solvane intentionally pairs **POC Elemental Ways** with **Melee (`1-2` tiles) vs Distance (`3+` tiles)** rather than adding a second conflicting `Single vs Area` axis. This keeps builds legible and gear upgrades rewarding.

#### Pillar 3: Tempo & Control (Tactical Positioning & Turn Priority)

| Stat Key | Per-Point Gain | Hard Cap | Every 5 Points Resonance Bonus (Huge Spike) | Total at Rank 5 | Total at Rank 10 / Max |
|---|---|---:|---|---|---|
| `lock` | `+4` Lock | Uncapped | `+8` bonus Lock per 5 pts (to Rank 20) | `+28 Lock` | `+56 / +112` at Rank 20 |
| `dodge` | `+4` Dodge | Uncapped | `+8` bonus Dodge per 5 pts (to Rank 20) | `+28 Dodge` | `+56 / +112` at Rank 20 |
| `skirmish` | `+3` Lock & `+3` Dodge | Uncapped | `+5` Lock & `+5` Dodge per 5 pts (to Rank 20) | `+20 Lock, +20 Dodge` | `+40/+40` at Rank 10 |
| `initiative` | `+4` Initiative | `20` pts | `+8` bonus Initiative per 5 pts | `+28 Initiative` | `+56 / +112` at Rank 20 |
| `resolve` | `+1` Resolve (AP/MP/push ward) | `20` pts | `+2` bonus Resolve per 5 pts | `+7 Resolve` | `+14 / +28` at Rank 20 |

#### Pillar 4: Craft & Edge (Precision, Burst & Tactical Roles)

| Stat Key | Per-Point Gain | Hard Cap | Every 5 Points Resonance Bonus (Huge Spike) | Total at Rank 5 | Total at Rank 10 / Max |
|---|---|---:|---|---|---|
| `crit_chance` | `+1%` Crit Chance (`1.25x` strike) | `20` pts | `+8%` Critical Mastery per 5 pts | `+5% Crit, +8% Crit M.` | `+10% Crit, +16% / +20% & +32%` |
| `block_chance` | `+1%` Block Chance (`-20%` direct hit) | `20` pts | `+2%` Max HP starting Shield per 5 pts | `+5% Block, +2% Shld` | `+10% Block, +4% / +20% & +8%` |
| `crit_mastery` | `+4%` Critical Mastery | Uncapped | `+6%` bonus Critical Mastery per 5 pts (to Rank 20) | `+26% Crit Mastery` | `+52% / +104%` at Rank 20 |
| `rear_mastery` | `+5%` Rear / Backstab Mastery | Uncapped | `+8%` bonus Rear Mastery per 5 pts (to Rank 20) | `+33% Rear Mastery` | `+66% / +132%` at Rank 20 |
| `heal_mastery` | `+5%` Heal & Shield Mastery | Uncapped | `+8%` bonus Heal & Shield Mastery per 5 pts (to Rank 20) | `+33% Heal/Shield` | `+66% / +132%` at Rank 20 |
| `berserk_mastery` | `+6%` Berserk Mastery (`HP <= 50%`) | Uncapped | `+10%` bonus Berserk Mastery per 5 pts (to Rank 20) | `+40% Berserk` | `+80% / +160%` at Rank 20 |
| `flank_ward` | `+3%` Rear & Crit Resist | `20` pts | `+5%` bonus Rear & Crit Resist per 5 pts | `+20% Flank/Crit Res` | `+40% / +80%` at Rank 20 |

#### Pillar 5: Bell-Toll Major Points (`Lv 10, 25, 45, 100, 160`, All Strictly `MAX 1`)

| Major ID | Solvane Name | Exact Power Spike | Hard Cap | Combat Clamp & Anti-Runaway Guard |
|---:|---|---|---:|---|
| `major_ap` | **Sun-Bell Cadence** | `+1 AP` | `1` | Total `AP <= 12` (never enables infinite casts) |
| `major_mp` | **Wind-Stride** | `+1 MP` & `+15%` Harmonic Mastery | `1` | Total `MP <= 6` |
| `major_range` | **Far-Sight** | `+1 Range` & `+20%` Harmonic Mastery | `1` | Modifiable spells only; `max_range <= 12` |
| `major_lp` | **Ley-Well** | `+2 Max LP` & `+1` Starting LP | `1` | Total `max_lp <= 10` |
| `major_di` | **Resonant Strike** | `+10%` Final Damage Inflicted | `1` | Net Final `%DI` clamped `-50..=100` |
| `major_aegis` | **Bell-Cast Aegis** | `+10%` All Elem. Resist & `+15%` Shield Given | `1` | Player resist clamped `-50..=75%` |
| `major_mend` | **Mend-Chorus** | `+10%` Final Heals Performed & `+15%` Harmonic | `1` | Heal multiplier clamped `<= 250%` |
| `major_echo` | **Echo-Venom** | `+15%` Indirect / Reaction / DoT & `+20%` Harmonic | `1` | Applies to `Burning`, `Poisoned`, `Push` collision, `Flare`/`Conductive` |

### 4.3 Integer Combat Math & Formal Verification Invariants (`crates/sim-math`)

Every formula remains `const fn`, zero-dependency, integer-only (no `f32`/`f64`), preserving full compatibility with `cargo-kani` and Google Anneal (`Rust MIR -> Lean 4`):

1. **Mastery & Strike Pipeline (`sim-math/src/combat.rs`):**
   - Raise single-strike total mastery clamp from `150` to `400` (`effective_mastery = (elem_way + harmonic + matching_spatial + matching_situational).min(400)`), converting to permille `1000 + effective_mastery * 10` (`1000..=5000`, fits `u16` with `> 13x` headroom!).
   - Stage 1 (Mastery): `p1 = scale_damage_permille(base, 1000 + effective_mastery * 10)`
   - Stage 2 (Crit, if proc): `p2 = scale_damage_permille(p1, 1250)` (`1.25x`)
   - Stage 3 (Facing: Front `1000`, Side `1100`, Rear `1250`): `p3 = scale_damage_permille(p2, facing_permille)`
   - Stage 4 (Final Damage Inflicted `-50..=100%` -> `500..=2000` permille): `p4 = scale_damage_permille(p3, final_di_permille)`
   - Stage 5 (Block, if direct hit & proc): `p5 = scale_damage_permille(p4, 800)` (`0.80x`)
   - Stage 6 (Elemental Resist clamped `-50..=75%`): `p6 = apply_elemental_resist(p5, resist_pct)`
   - Stage 7 (Barrier, if charges > 0): `final_hit = p6.saturating_sub(barrier_absorption)`
   - Stage 8 (Shield -> HP): `apply_damage(hp, shield, final_hit)`
2. **Mandatory Kani & Lean 4 Proof Harnesses (`sim-math/src/aptitudes_proofs.rs`):**
   - **Monotonicity:** For all `lv1 <= lv2` and every `Pillar`, `pillar_budget(lv1, p) <= pillar_budget(lv2, p)`.
   - **Zero Dead Levels:** For all `2 <= lv <= 200`, total core points strictly increases by `2` (`lv <= 20`) or `1` (`lv > 20`).
   - **Budget Conservation:** `validate_allocation(level, class, alloc)` accepts ONLY if every pillar's sum `<= pillar_budget(level, pillar)`, every stat `<= stat_cap`, blocked Order Way `== 0`, and every Major flag `<= 1`.
   - **Zero Overflow & Clamp Safety:** For arbitrary `base: u32`, `level: u16`, and any valid `AptitudeSheet`, derived `max_hp`, `ap (<=12)`, `mp (<=6)`, `lp (<=10)`, `shield (<= max_hp/2)`, `resist (-50..=75)`, and `strike_damage` never panic, never overflow, and preserve `hp_after <= hp` and `shield_after <= shield`.
   - **Atomic Respec Conservation:** Resetting a sheet and re-allocating produces `spent + remaining == pillar_budget(level, pillar)` with zero point drift.
3. **Migration of Existing Characters (`server-db`):**
   - Existing `characters` rows carry `allocated_stats` from the old flat `5`/level pool. On schema upgrade, migrate `character_aptitudes` with a clean **Free Full Respec** (setting spent counts to `0` and unlocking full deterministic `pillar_budget(level, *)` across all 5 pillars, notifying the player via a golden Atelier toast: *"Characteristics upgraded: all pillar and Major points ready to assign [C]"*). Zero lost progression, zero orphaned `Power` points!

---

## 5. UI/UX Teardown: Wakfu & Dofus 3 Unity vs Solvane's Current Dropdown

### 5.1 Reference UI Ergonomics Measured via REA

| Ergonomic Pattern | Wakfu 1.90 (`cRJ` + `cTl` + Nightflow) | Dofus 3 Unity (`characterSheetUi` + `StatBoostUi`) | Why It Works |
|---|---|---|---|
| Window modes | `cRJ` compact `560x424` / expanded `560x824`; `cTl` build sheet `1120x824` (or `880x824`) | `btn_simpleView` (main orbs + graph + 2-col) vs `btn_detailedView` (`btn_searchFilter`) | Casual reading stays compact; build crafting opens wide with zero clutter |
| Category visibility | `aptitudes/leftCategories` + `aptitudes/rightCategories` side-by-side | All primary stats listed simultaneously in `ctr_statList` (`StatBoostItem`) | Zero dropdown menus; entire decision space visible in one scan |
| Inline stepper controls | `[-]` + editable number (`aptitudeTextEditorRight`) + `[+]`; `Click=1`, `Shift=10`, `Alt=Max` | Per-row stepper + cost ratio (`lbl_costValue`) + live total (`lbl_totalStatValue`) | Fast micro-adjustments AND instant bulk spending |
| Staging & Respec | Local draft (`hasUnsavedChanges`) + `Save` / `Discard` / `Reset` + shareable `aptitudeCodeTE` | Footer `lbl_pointsToDistribute` + `btn_reset` + `btn_valid` atomic commit | Zero fear of misclicks; 1 atomic RPC instead of 20 round-trips |
| Milestone anticipation | Per-category `"Next activation at Lvl. X"` (`aptitude.nextLevelActivation`) | `StatFloorsTooltip` (`lbl_floor`, `lbl_cost`) showing exact threshold jumps | Players always have a tangible next-level goal |
| Source breakdown | `resist.for.charac.sheet` (`%` + flat) + per-stat hover current/next effect | `MainStatDetailsTooltip` (`Base`, `Equipment`, `Consumable`, `Temporary` with icons) | Explanations appear on hover where the eye already is, not in a hidden tab |
| Luminance & color | Nightflow base `#1d2026` (`Y=0.01434`), HP `#d82b45`, AP `#328dda`, MP `#55aa55`, WP `#30cfa6`, positive `#84dd63`, negative `#ff6666`, gold `#e7d2a6` | Standard base `Y=0.01342`, `15.08:1` primary contrast, `8.34:1` secondary | High legibility over bright exterior terrain; shape + color encode state |

### 5.2 Eight Concrete Flaws in Solvane's Current Characteristics Window (`characteristics.js`)

1. **Single-Stat `<select id="attribute">` Dropdown Trap (`characteristics.js:141-150`):** Players can inspect and spend on only 1 of 9 stats at a time via an OS dropdown widget, hiding all other options, caps, and relative values.
2. **Instant Irreversible Network Commits (`characteristics.js:168`, `character.js:138`):** Clicking `+1`, `+5`, `+10`, or `Max` immediately writes `POST /api/character/stats`, locking the entire window (`aria-busy=true`) with zero Undo, zero Cancel, and zero Free Restat.
3. **No Live Delta Preview While Allocating:** `dashboard(hero, preview)` is only passed deltas from the separate `Presets` tab (`characteristics.js:119`); hovering or spending in `Allocation` never previews how HP, Initiative, Lock/Dodge, or Mastery bars will move.
4. **Cluttered Legacy Option & Invisible Caps:** Disabled legacy `Power` (`characteristics.js:144-147`) and Order-blocked Ways pollute the dropdown, while caps (`20`, `50`) are buried in 11px footer hint text (`characteristics.js:171-172`).
5. **Cramped `356 x 654` Single Column (`atelier.css:107`):** Stacking 4 orbs, secondary bar, 4-element dual-meter table, 3 tab buttons, unspent banner, `<select>`, 5 breakdown pills, 4 spend buttons, hint line, and XP gauge in `356px` forces cramped inner scrolling right inside the allocation controls.
6. **Zero Decrement (`[-]`), Modifier Shortcuts, or Direct Entry:** No way to test `-1`, `Shift+Click`, or `Alt+Click` before committing.
7. **Zero Milestone / Major Point Anticipation:** No visual tracker for next Major Bell-Toll level or next 5-point Resonance Breakpoint.
8. **Tab-Locked Source Breakdown:** Checking `Base + Gear + Set + Charm = Total` forces switching away from Allocation to a dense `Sources` table (`characteristics.js:95-106`), rather than surfacing instant hover tooltips on every orb and row.

---

## 6. Gilded Atelier Characteristics UI/UX Redesign

### 6.1 Surface Palette & Contrast Tokens (Sun-Ink Gilded Atelier)

Aligned strictly with `crates/client-web/static/css/atelier.css` (`#0e222c` base, `Y = 0.01419`), guaranteeing `>= 4.5:1` text contrast and color-blind-safe shape coding (hatched resistance bars, diamond milestone pips, signed `+` / `-` glyphs):

| Semantic Role | Hex / Gradient Token | Contrast vs `#0e222c` | Usage |
|---|---|---:|---|
| Panel Frame Backing | `linear-gradient(145deg, #0e222c 15%, #091821)` | Base (`Y=0.01419`) | Solid opaque underlay over bright Dawnbreak/Valdoria scenery |
| Gilded Brass Border | `var(--metal)` (`#784319 -> #ffe4a0 -> #c88a3c`) | Border accent | Outer 2px beveled frame + corner spandrels + Major card rim |
| Primary Ink | `#f8edda` (`var(--ink)`) | `14.11:1` | Stat values, names, active labels |
| Secondary Ink | `#b8ced0` (`var(--soft)`) | `9.95:1` | Per-point rates, cap denominators, next-level cadence |
| Gilded Gold Emphasis | `#f6d18b` (`var(--gold)`) | `11.23:1` | Section headers, unlocked 5-pt resonance diamonds, Major titles |
| Pending / Staged Delta | `#8cf0d7` (`var(--aqua)`) & `#99edb0` (`var(--green)`) | `12.6:1` / `13.4:1` | Live `+Δ` orb badges, staged preview fills, active tab underline |
| Primary Commit CTA | `linear-gradient(#ffebae, #edc073 48%, #d89b4b 52%, #f3c170)` | Dark ink `#312211` (`10.2:1`) | `Validate Build` atomic commit button |
| Vitals Orbs | HP `#db3847`, AP `#ee9826`, MP `#2cbd8b`, LP `#238ddc` | White text + dark halo | Live orbs with floating `+Δ` preview pill on top-right |
| Elemental Ways | Solar `#ff9953`, Tide `#5ddfff`, Gale `#87ecb8`, Root `#dabb78` | High chroma on `#060e14` | Solid Mastery fill + diagonal-hatched Resistance fill |

### 6.2 Responsive Layout Wireframes (`1920x1080` & `1440x900`)

#### Expanded Atelier Build Mode (`780 x 654` px, default on `>= 1280px` when allocating or expanded)

Fits cleanly on the left/center-left at `1440x900` (`x=18, y=122`, leaving `642px` clear on the right for the world or Equipment Paperdoll `[I]` at `x=986` on `1920x1080` with `188px` open vista between them!).

```text
+======================================================================================+
| [O] CHARACTERISTICS · LYRA (LV 10 · AEGISWARDEN)        [Compact] [Pin] [ - ] [ X ]  |
+===================================+==================================================+
| LEFT COLUMN (330px): LIVE PREVIEW | RIGHT COLUMN (442px): 5-PILLAR APTITUDE ALLOCATOR|
|                                   |                                                  |
|   ( 288 )  ( 7 )   ( 3 )   ( 6 )  | [Fort +5] [Ways +5] [Temp +4] [Crft +4] [*Maj +1]|
|   +40 HP  +1 AP                   |  Next:12   Next:12   Next:11   Next:11   Next:25 |
|     HP      AP      MP      LP    +--------------------------------------------------+
|                                   | WAYS & MASTERY · 5 pts left · Next pt: Lv 12     |
|  +-----------------------------+  |                                                  |
|  | Init 48 | Lock 45 | Dodge 10|  | [Sun] Solar Way   (+3%/pt)   5/25  [-][ 5][+][+5]|
|  | Crit 5% | Blk 0%  | Rng +0  |  | [=====<>=====<>=====<>=====<>=====]  +20% (+5!) |
|  +-----------------------------+  |       *5     10     15     20     25             |
|                                   |                                                  |
|  ELEMENTAL WAYS (Hover = Sources) | [Leaf] Root Way   (+3%/pt)   0/25  [-][ 0][+][+5]|
|  [Sun]  Solar  [====|..] 20% | 2% | [.....<>.....<>.....<>.....<>.....]   +0%        |
|  [Wind] Gale   [==.....]  8% | 0% |                                                  |
|  [Leaf] Root   [=......]  4% | 0% | [Wind] Gale Way   (+3%/pt)   0/25  [-][ 0][+][+5]|
|  [Drop] Tide   [Sealed by Order]  | [.....<>.....<>.....<>.....<>.....]   +0%        |
|                                   |                                                  |
|  > Secondary & Combat Stats [Q]   | [Star] Harmonic   (+2% all)  0/--  [-][ 0][+][+5]|
|    Melee +0% · Dist +0% · Rear 0% | [.....<>.....<>.....<>.....<>.....]   +0%        |
|    Barrier 0 · %DI +0% · Shield 0 |                                                  |
|                                   | [Swrd] Melee 1-2  (+4%/pt)   0/20  [-][ 0][+][+5]|
|  +-----------------------------+  | [Bow]  Dist  3+   (+4%/pt)   0/20  [-][ 0][+][+5]|
|  | * NEXT BELL-TOLL MAJOR: LV25|  | [Hrt]  Vigor HP   (+15/pt)   0/--  [-][ 0][+][+5]|
|  | [######........] 1/5 Majors |  |                                                  |
|  +-----------------------------+  +--------------------------------------------------+
|  XP [############.......] 62%     | 6 pts staged  [Free Restat] [Undo] [VALIDATE (6)]|
+===================================+==================================================+
```

#### Bell-Toll Major Tab View (Right Column `442px` when `[*Maj +1]` Tab Is Active)

```text
+--------------------------------------------------+
| * BELL-TOLL MAJOR · 1 pt left · Next: Lv 25      |
|   Select 1 milestone capstone (each MAX 1):      |
+------------------------+-------------------------+
| [X] SUN-BELL CADENCE   | [ ] WIND-STRIDE         |
|  +1 AP  (6 -> 7 / 12)  |  +1 MP · +15% All Ways  |
|  * STAGED (1/1)        |  (3 -> 4 / 6 MP)   0/1  |
+------------------------+-------------------------+
| [ ] FAR-SIGHT          | [ ] LEY-WELL            |
|  +1 Range · +20% All   |  +2 Max LP · +1 Start   |
|  Modifiable range 0/1  |  (6 -> 8 / 10 LP)  0/1  |
+------------------------+-------------------------+
| [ ] RESONANT STRIKE    | [ ] BELL-CAST AEGIS     |
|  +10% Final Damage     |  +10% All Res · +15% Sh |
|  Multiplicative   0/1  |  Resist cap 75%    0/1  |
+------------------------+-------------------------+
| [ ] MEND-CHORUS        | [ ] ECHO-VENOM          |
|  +10% Final Heals      |  +15% Indirect / DoT    |
|  +15% All Ways    0/1  |  +20% All Ways     0/1  |
+------------------------+-------------------------+
| 1 Major staged   [Free Restat] [Undo] [VALIDATE] |
+--------------------------------------------------+
```

#### Field Compact Mode (`384 x 660` px, optional toggle & `< 1120px` auto-reflow)

Shows ONLY the Left Column (4 Vitals Orbs + Tactical Strip + Elemental Matrix + Collapsible Secondary Stats + Next Major Ribbon) plus a prominent gilded button **`[Allocate +N Points ->]`** that expands the Right Column smoothly (or flips to an Allocator tab on `< 1120px` narrow viewports without shrinking fonts!).

### 6.3 Interaction Ergonomics & State Machine

1. **Zero-Latency Local Staging (`draft` object):**
   - Opening `[C]` initializes `draft = structuredClone(hero.aptitudes)`.
   - Every `[-]` / `[+]` / `[+5]` click, direct numeric input edit, or Major card toggle mutates ONLY `draft` locally in `< 1 ms` and immediately runs the pure client stat projection (identical to `sim-math::project_aptitudes`) to light up green/aqua `+Δ` badges on every orb, mastery bar, resistance bar, and secondary stat!
   - When `draft` hits any `5`-point diamond pip (`5, 10, 15, 20, 25`), the diamond illuminates in `#ffe4a0` gold and pulses softly (respecting `prefers-reduced-motion: reduce`), displaying a crisp inline tag (`+5% Solar · +2% Res!`).
2. **Wakfu-Proven Modifier Shortcuts + Accessibility:**
   - `Click` on `[+]` / `[-]`: `±1` point.
   - `Shift + Click`: `±5` points (jumps cleanly to the next 5-point Resonance Breakpoint!).
   - `Alt + Click` (or `[Max]` tooltip shortcut): fills to stat cap or remaining pillar budget / clears stat to `0`.
   - Clicking the numeric rank (`5/25`) turns it into a compact numeric input (`ArrowUp/Down`, `Enter`, `Escape`) for instant exact entry.
   - Every button has full `aria-label`, `tabIndex`, and visible `#fff3b7` focus outlines.
3. **Inline Dofus-Style Source Breakdown Tooltips:**
   - Hovering or focusing ANY Vitals Orb, Tactical Stat, or Elemental Bar shows a structured tooltip card:
     `Base · Aptitudes (+Resonance) · Gear · Set · Charm = Total (Cap)`
   - Hovering ANY 5-point diamond pip shows the exact **Resonance Breakpoint Tooltip** (`Rank 5: +5% Solar Mastery & +2% Solar Resist`).
   - Eliminates the clunky separate `Sources` tab while preserving complete transparency!
4. **Atomic Commit, Undo & Free Restat:**
   - **`[Undo]`:** Resets `draft` back to `hero.aptitudes` locally with zero network traffic.
   - **`[Validate (N)]`:** Sends ONE atomic `POST /api/character/aptitudes` payload containing the full desired `AptitudeSheet` (plus `expected_version` optimistic concurrency token, matching `paperdoll.js`'s battle-tested pattern). Server validates all 5 pillar budgets, Order Way blocks, caps, and idle/non-combat state in a single SQLite WAL transaction, returning the authoritative `Build` snapshot.
   - **`[Free Restat]`:** Out-of-combat, outside active dungeons, and while stationary, resets all 5 pillars to `0` inside `draft` (so players can immediately redistribute and click **`Validate`** in ONE atomic round-trip, with zero separate restat penalty during testing and Act I-II exploration; optional Build Page presets at Guild Shrines in later waves).
   - **Clean Guard States:** During combat or walking, stepper buttons disable cleanly with a single sticky status bar (`"Finish walking or combat to modify characteristics"`), never trapping the close `[X]` button.

---

## 7. Ready-to-Approve Implementation Plan (Wave 39 Scope)

Designed cleanly for parallel execution across **Claude Opus 5.6** (architecture, ADR, `sim-math` proofs & integration review) and **Codex 6.3** (server/DB persistence, combat plumbing, Gilded Atelier UI & contract tests), strictly obeying `ratchets.toml`:

### 7.1 Concrete File & Line-Budget Map

| Crate / Layer | Target File | Scope | Budget Compliance |
|---|---|---|---|
| Architecture | `docs/adr/ADR-0039-five-pillar-characteristics-and-major-milestones.md` | Lock schema, formulas, migration, and atomic HTTP contract | Design record |
| Pure Math + Proofs | `crates/sim-math/src/aptitudes.rs` (new) + `aptitudes_proofs.rs` (new) | `Pillar`, `AptitudeSheet`, `MajorChoice`, `pillar_budget`, `stat_bonus_with_resonance`, `validate_aptitudes`, `project_aptitudes`, Kani & Lean 4 harnesses | `~220` + `~140` LOC (`<= 500`), `0` external deps |
| Combat Math | `crates/sim-math/src/combat.rs` | Expand mastery ceiling `150 -> 400`, add Crit/Block/FinalDI/Barrier pure `const fn` pipeline | `+60` LOC (`<= 500`) |
| Domain & DB | `crates/auth/src/stats.rs`, `crates/server-db/src/builds.rs` (+ `aptitudes.rs` submodule) | SQLite `character_aptitudes` table, free migration respec, atomic `save_aptitudes(owner, id, sheet, expected_version)` writer, `Build` projection | Keep every Rust file `<= 500` LOC |
| Simulation | `crates/sim-core/src/world/combat/units.rs`, `effects.rs`, `forecast.rs` | Wire `HeroStats` extensions (`barrier`, `crit_pct`, `block_pct`, `melee_pct`, `dist_pct`, `rear_pct`, `heal_pct`, `berserk_pct`, `indirect_pct`, `range_bonus`, `major_bits`) into live hits and forecasts | Respect `sim_core_max_ecs_struct_fields <= 14` (nest inside `Book` / `CombatProfile` value struct!) |
| Zone HTTP | `crates/server-zone/src/auth_http/characters.rs`, `world_room/actions.rs`, `world_room/combat.rs` | Add atomic `POST /api/character/aptitudes` (keep legacy `/api/character/stats` returning `410` or delegating cleanly for test migration) | `<= 500` LOC |
| Frontend UI | `crates/client-web/static/js/ui/characteristics.js` (~260 LOC), `characteristics_catalog.js` (~140 LOC), `templates/atelier.js`, `atelier_wm.js`, `atelier_copy.js`, `css/characteristics.css` (~220 LOC) | 2-column Gilded Atelier split (`780x654` / `384x660`), 5 Pillar tabs, inline `[-][+][+5]`, diamond 5-pt pips, Major 2x4 grid, hover source tooltips, `Validate / Undo / Free Restat`, 5-locale copy (`EN/FR/ES/PT/JA`) | Every frontend file `<= 450` LOC; **`0` WASM bytes** |
| Verification | `just check-ratchets`, `cargo test`, `cargo kani -p sim-math`, `cargo anneal verify`, `atelier_test.mjs`, live GPU browser visual QA at `1920x1080` and `1440x900` | Full automated + visual verification | `0` failures, `<= 768 KiB` WASM |

### 7.2 Step-by-Step Wave 39 Execution Sequence

1. **Phase 1 (Math & Formal Proofs):** Author `ADR-0039` + `crates/sim-math/src/aptitudes.rs` + `aptitudes_proofs.rs`; prove budget monotonicity, zero overflow, cap enforcement, and conservation under `cargo test`, `cargo kani -p sim-math`, and `cargo anneal verify`.
2. **Phase 2 (Authoritative Persistence & Combat Integration):** Add `character_aptitudes` migration + atomic `DbReactor::save_aptitudes` in `server-db`, update `HeroStats` / `BattleUnitSnapshot` / `forecast.rs` in `sim-core` (keeping all ECS components `<= 14` fields), and expose `POST /api/character/aptitudes` in `server-zone` with optimistic `version` check and combat/walking guards.
3. **Phase 3 (Gilded Atelier Characteristics UI):** Replace the `<select id="attribute">` block in `templates/atelier.js`, `characteristics.js`, `characteristics_catalog.js`, `characteristics.css`, `atelier_wm.js`, and 5-locale `atelier_copy.js`; update `atelier_test.mjs` and `live_contracts.mjs` to test local staging, `Shift+Click` (+5), 5-point Resonance capstone preview, Major toggling, Undo, Free Restat, and atomic Validate commit.
4. **Phase 4 (Live GPU & Multi-Resolution QA):** Verify at both `1920x1080` and `1440x900` (plus `<1120px` compact reflow) that:
   - `[C]` opens cleanly without overlapping the bottom command console,
   - `[C]` and `[I]` coexist cleanly on `1920x1080`,
   - Staging `5` points in `Solar Way` lights up the Rank 5 gilded diamond and immediately updates the Solar bar to `+20%` and Solar Resist to `+2%` BEFORE clicking Validate,
   - Toggling `Sun-Bell Cadence (+1 AP)` updates the AP orb (`6 -> 7`, `+1 AP` aqua chip) immediately and commits atomically on `Validate`,
   - `just check-ratchets` passes with `wasm_gzip_kib <= 768`, `i18n_missing_keys == 0`, and `forbidden_dashes == 0`.

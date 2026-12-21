# Solvane Canonical Progression, Quests, Auto-Follow, Cinematics & Zone Level Ladder

Clean-room synthesis inspired by Dofus 3 Unity (Dofus Pour Les Noobs Incarnam -> Astrub progression), Wakfu (MethodWakfu Astrub -> Nations -> Mount Zinit ladder), and modern zero-friction RPG UX. Zero proprietary Ankama names, assets, or strings.

## 1. World Level-by-Zone Ladder (Lv 1 to Lv 200 Horizon)

Every region, sub-district, World Atlas pin, Zone Arrival Banner, and roaming monster pack displays its exact recommended level band so players always know where they belong.

| Zone / Frontier | Role | Level Band | Key Landmarks & Dungeons | Story Arc |
|---|---|---:|---|---|
| **Dawnbreak Isle** | Starter Sky Sanctuary (Incarnam role) | `Lv 1 - 15` | 7 Districts (`A..G`), 7 Workshops, **Silent Crypt (`Lv 8-12`)**, Dawn-Skiff Pier | Act I Prologue & Ch. 0 + 10 Side Errands |
| **Valdoria Mainland** | First Mainland City & Plains (Astrub role) | `Lv 15 - 25` | Bridge-Keeper Watch, Tally Altar, Guild Shrine, **Belfry of the Bell-Archon (`Lv 20-25`)** | Act I Ch. 1 + Mainland Citizen Quests |
| **Solmere Marshes** | Coastal Salt-Marsh Frontier | `Lv 25 - 35` | Tide-Cantor Quay, Tidal Causeway, *Sunken Lighthouse* hook | Act I Ch. 2 + Coastal Mysteries |
| **Aethelwood Canopy** | Ancient Root-Warden Forest | `Lv 35 - 45` | Root-Warden Shrine, Hollow Grove, *Heartroot Sanctum* hook | Act I Ch. 3 + Ancient Grove Quests |
| **Vaelen-Koi (Four-Lantern Atoll)** *(Unlockable Island)* | Elemental Mist-Peak Sanctuary (Pandala role) | `Lv 30 - 45` | Four Elemental Shrines (`Solar/Tide/Gale/Root`), Ink-Spirit Pagodas | Unlock Quest: *Bridge of Four Lanterns* |
| **Coralis Canopy (Glass Alchemist Isle)** *(Unlockable Island)* | Coral Reef & Giant Banyan Canopy City (Otomai role) | `Lv 45 - 65` | Singing Reef, Canopy Treehouses, Alchemist Spire (unlocks Build Respec) | Unlock Quest: *Charts of the Singing Reef* |
| **Rimehold (Frost-Locked Fjord)** *(Unlockable Island)* | Cursed Glacier Harbor & Geothermal Wastes (Frigost role) | `Lv 65 - 110` | Lantern Harbor, Frozen Pine Ridge, Glacier Citadel (3-tier dungeons) | Unlock Quest: *The Brass Icebreaker* |
| **Chorus Rift** *(Endgame Dimension)* | Fractured Time-Resonance Sky Dimension | `Lv 110 - 200` | Primordial Shard Sanctums, Mythic Resonance Tiers | Unlock Quest: *Reassembly of the Six Shards* |

### Quest-Gated World Unlock Chain (Earned Exploration on World Atlas `[M]`)
Every region and signature island starts **charted-but-locked** on the World Atlas (`[M]`) with its level band, lore summary, and exact **Unlock Quest** displayed on hover. Completing the unlock quest plays an in-engine **Voyage / Crossing Cinematic**, lifts the golden lock seal on the Atlas, and opens its Waystone / Harbor route permanently:
1. **Dawnbreak Isle (`Lv 1-15`) -> Valdoria Mainland (`Lv 15-25`):** Complete *Ch. 0: Dawn-Skiff Certification* at Sky-Harbor Pier.
2. **Valdoria (`Lv 15-25`) -> Solmere (`Lv 25-35`) & Aethelwood (`Lv 35-45`):** Complete *Ch. 1: The Bridge-Keeper's Oath* & restore the Mainland Waystone Seal.
3. **Solmere -> Vaelen-Koi (`Lv 30-45`, Four-Lantern Atoll):** Complete *Bridge of Four Lanterns* with the Tide-Cantor to open the mist-bridge into four elemental sanctuaries dedicated to mastering all four Elemental Ways.
4. **Sky-Harbor / Solmere -> Coralis Canopy (`Lv 45-65`, Glass Alchemist Isle):** Craft a *Resonance Compass* and complete the *Charts of the Singing Reef* sea voyage to reach the bioluminescent coral shores and towering banyan research spire (unlocking the Alchemist's Order Respec rite).
5. **Valdoria Harbor -> Rimehold (`Lv 65-110`, Frost-Locked Fjord):** Forge a *Solar-Core Hull Plate* and embark on *The Brass Icebreaker* expedition into a snow-locked harbor trapped in eternal frost since the Age of Stillness, unlocking a multi-chapter glacier dungeon arc.

### Dawnbreak Isle Internal Level Curve (`Lv 1 - 15`)
- **Districts A & B (Awakening Dais, Windmill Terraces, Sun-Dew Brook):** `Lv 1 - 5` (first gathering, workshop craft, basic combat & placement).
- **Districts C, D & E (Blossom Grove, Quarry & Forge, Resonance Amphitheater):** `Lv 5 - 9` (Elemental Ways unlock, 2-3 mob group fights, Dawnbreak Initiate & Sun-Dew Artisan sets).
- **District F (Sunken Cloister & The Silent Crypt):** `Lv 8 - 12` (first 3-chamber dungeon + Resonance Tier 1 intro).
- **District G (Sky-Harbor Village & Dawn-Skiff Pier):** `Lv 12 - 15` (capstone island trials + cinematic Dawn-Skiff descent to Valdoria `Lv 15-25`).

## 2. Click-to-Follow Auto-Nav & Guided Quest UX

Players should never get lost or need an external wiki to locate their next quest step:
1. **Main vs. Side Distinction:**
   - **Main Chronicle (`[Main]`, Gold Ribbon):** Drives Act I lore, unlocks zones/dungeons, and triggers story cinematics.
   - **Side Errands (`[Side]`, Teal Ribbon):** Optional profession, ecology, militia, and citizen stories awarding extra XP, Sunmarks, cosmetics, and Success points.
2. **One-Click `Follow` (`Suivre`) & `Walk There`:**
   - Clicking **Follow** on any quest in `[J]` Quest Journal or `Chronicles` pins it as the active compass target, draws a glowing ground waypoint ribbon + overhead diamond beacon on the exact target NPC, harvest site, workshop, mob pack, or dungeon entrance.
   - Clicking **Go / Auto-Guide** computes a walkable path using the existing client/server pathfinder and walks the hero smoothly to the target (or guides the hero to the Dawn-Skiff / Waystone with a clear cross-zone prompt if the step is in another zone!).
3. **Zero Pixel Hunting:**
   - Active quest targets pulse with a readable gold (`Main`) or teal (`Side`) ring + floating `!` (new), `?` (turn-in), or diamond (interact/harvest) icon visible at isometric camera distance.

## 3. Expressive NPC Interactions & In-Engine 3D Cinematics

Keep every cinematic lightweight (`0` video files, `0` WASM bloat) by driving our existing WebGL2 camera and rigged NPCs directly from structured JSON beats:
1. **Dialogue Camera Framing (`CinematicCam`):**
   - Talking to a Story NPC eases the camera smoothly to a warm two-shot angle framing your hero and the NPC face-to-face, softly dimming peripheral HUD clutter and restoring cleanly when dialogue closes.
2. **Expressive NPC Gestures:**
   - Each dialogue beat carries an optional gesture cue (`greet_wave`, `respect_bow`, `staff_raise`, `point_landmark`, `chant`) played immediately on the NPC's rig/pose.
3. **Milestone Cinematics (Skippable via `Space` / `Esc`):**
   - **Awakening on Dawnbreak Dais:** Gentle orbit swoop down onto the Sun-Bell Plaza + Act I Prologue card.
   - **Dawn-Skiff Descent to Valdoria:** Scenic camera glide over the cloud sea as the skiff descends toward Valdoria Mainland (`Lv 15 - 25`).
   - **Boss Chamber Intro (Silent Crypt & Belfry Spire Crown):** Dramatic 2.5-second sweep up to `Mob_BellArchon_Boss` + golden letterbox boss title banner before Placement Phase begins.

## 4. Integrated In-Game Encyclopedia (`[B]`) & Success System (`[U]`)

Eliminate the need for third-party fansites by serving everything from our Single Source of Truth (`/api/encyclopedia` & `/api/achievements`):
- **Encyclopedia (`[B]`):** 4 searchable, filterable tabs:
  1. **Bestiary:** Every monster species, level band, zone, HP, Elemental Resistances (`% Solar / Tide / Gale / Root`), AI Archetype (`Pursuer / Skirmisher / Protector / Controller`), and exact server drop table percentages!
  2. **Items & Sets:** Every equippable item, tonic, key, and Equipment Set (`2pc / 3pc` bonuses) with **1-click 3D Preview on your Hero Paperdoll** and exact crafting recipe / drop source!
  3. **Professions & Recipes:** All 4 professions (`Harvester`, `Alchemist`, `Artificer`, `Runesmith`), station locations, and ingredients.
  4. **Dungeons & Zones:** Every zone's level band (`Lv 1-15`, `Lv 15-25`, etc.), chamber mechanics, and Resonance Tier `1..3` rewards.
- **Success / Achievements (`[U]`):** Server-authoritative SQLite `character_achievements` across 5 categories:
  1. **Exploration** (Discover all 7 Dawnbreak Districts, Reach Valdoria/Solmere/Aethelwood, Ride the Dawn-Skiff)
  2. **Chronicles & Quests** (Complete Dawnbreak Prologue, Complete 5 Side Errands, Complete Act I Mainland)
  3. **Combat & Challenges** (Win with Backstab `+25%`, Complete 3 In-Fight Challenges, Win a Group Fight, Trigger Elemental Combo)
  4. **Dungeons & Bosses** (Clear Silent Crypt, Clear Belfry Story, Clear Resonance Tier 1/2/3, Shatter Bell-Archon Chime Shield)
  5. **Professions & Gear** (Reach Harvester Lv 5, Craft 5 Workshop Orders, Equip a full `3pc` Equipment Set)
  - Each Success awards **Success Points**, **XP**, **Sunmarks**, and optional **Cosmetic Titles** with an instant golden toast notification + one-click **Claim Reward** inside `[U]`!

## 5. Authoritative World Position & Mid-Fight Reconnection (Dofus / Wakfu Standard)

Players must never lose their location or battle progress on a browser refresh, network hiccup, or reconnect:
1. **Exact World Position Persistence (`server-db`):** Save `(space_id, x_mm, y_mm, z_mm, yaw_mrad)` durably on disconnect, zone transition, and periodic room checkpoint in SQLite WAL `DbReactor` so logging back in spawns you on the exact stone/road/pier where you left off.
2. **Seamless Mid-Fight Reconnection (`server-zone` + `sim-core`):**
   - Disconnecting during combat keeps the authoritative battle instance alive (never insta-forfeiting on a brief drop; holding a grace window and cleanly advancing turns if disconnected).
   - Reconnecting with that character automatically detects the active `CombatLease`, sends the exact current `BattleSnapshot` (turn, HP, AP/MP/LP, facing, `StateFlag`s, Challenge state, Boss Phase, and tactical board), and resumes combat smoothly with zero state corruption!

## 6. Per-Region Coherent Music, Monster Audio Banks & Regional Panoplies

1. **Coherent Region & Boss Music Themes (`assets/runtime/audio/`, Ogg Opus, `0` WASM bytes):**
   - Distinct musical identity per region with smooth crossfades: **Dawnbreak Isle** (sunlit harp/flute/wind-chime), **Valdoria** (warm Renaissance lute/strings & brass horn), **Solmere** (coastal celesta/marimba & tide swells), **Aethelwood** (deep cello/woodwind canopy resonance), **Silent Crypt** (haunting muffled bell-drone & stone echoes), and **Belfry of the Bell-Archon** (dramatic orchestral brass, choir-like organ & tolling bronze bells!).
2. **Distinct Monster Family Sound Banks (`assets/runtime/audio/monsters/`):**
   - Every monster family has dedicated attack, hit, and defeat foley cues (`hollow_echo`, `briar_thorn`, `bell_hound`, `bronze_sentinel`, `tide_lurker`, `bell_archon_boss`) so fights sound alive and tactile.
3. **Monster Families, Archmonsters, Bestiary Lore & Regional Panoplies:**
   - Organize every creature into a filterable **Monster Family** inside `[B]` Encyclopedia (checkbox filters by Family, Zone, Level Band, and Element, plus a dedicated **Archmonsters** category for rare golden-aura named world champions!):
     - **Sun-Meadow Kin** (`Dawnbreak Lv 1-6`, *Archmonster: Gildwing the First*) -> *Dawnbreak Initiate Panoply*
     - **Briar-Thorn Brood** (`Dawnbreak Grove / Aethelwood Lv 4-12 & 35-45`, *Archmonster: Bramblemaw the Untamed*) -> *Aethelwood Root-Woven Panoply*
     - **Hollow Bell-Echoes** (`Dawnbreak Cloister & Silent Crypt Lv 6-14`, *Archmonster: Vesper the Unrung*) -> *Sun-Dew Artisan Panoply*
     - **Clockwork Belfry Wardens** (`Valdoria & Belfry Lv 15-25`, *Boss: Bell-Archon*, *Archmonster: Pendulum-Seven*) -> *Valdoria Vanguard & Bell-Archon Relic Panoplies*
     - **Salt-Reef Lurkers** (`Solmere Lv 25-35`, *Archmonster: Skerry the Salt-Crowned*) -> *Solmere Tide-Caller Panoply*
     - **Chartered Frontier Families:** *Four-Lantern Ink-Spirits* (`Vaelen-Koi`), *Singing-Reef Alchimeras* (`Coralis Canopy`), *Frost-Bound Gearwolves* (`Rimehold`).
   - Every Family has canonical Broken-Chorus lore, shared elemental affinities/weaknesses, dedicated monster audio cues (`audio_catalog_v2.json`), a Family Completion **Success (`[U]`)**, and a signature **Regional Panoply**!

## 7. Permanent Visual Realism & Optical Water Standard

A dedicated Visual Realism pass continuously elevates lighting, shadows, VFX, and water using `@MengTo`'s `3d-ultra-realistic-water` + `creek.md` + `aaa-realism-persistence` + Nano Banana visual-critic loop (`>= 8/10`):
- **Eliminate flat Voronoi/milky turquoise water:** Replace artificial bright geometric Voronoi grids with smooth multi-octave Gerstner/analytic ripple normals, true optical Beer-Lambert transparency (clear amber-pebbled shallows -> deep natural alpine emerald-navy), accurate Schlick Fresnel (`F0 = 0.02`) sky/tree reflections, crisp HDR sun glitter paths, darkened wet shoreline stones, depth-rejected view-space refraction, and organic multi-ribbon frothy waterfalls!

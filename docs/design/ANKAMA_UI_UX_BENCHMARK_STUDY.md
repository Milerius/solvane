# Ankama UI/UX benchmark study for Solvane

## Executive summary

**Let players see what a choice changes before they commit.** Phase 4 already has painted spells, gilded edges and a 3D fitting studio. Yet opening a bag hides the character sheet, changing a piece requires a form control, and entering combat replaces the controls the player just learned. An unmodified level 1 hero reads as **120 HP in the world and 140 HP in combat**. These are concrete reasons the interface can feel provisional even when individual assets are polished. [S1-S4]

**Recommended direction.** Give Solvane a single dark blue-green dock with four fixed spell positions and a brass bell striker that marks the active turn. Let the landscape carry daylight. Reserve ivory paper for the journal, warm metal for the primary decision and cool enamel for persistent selection. Put a live hero, four socket targets, a bag grid and a pinned comparison in one window. A first victory should point directly to the charm it can already buy.

| Decision | Local evidence | Solvane acceptance target |
|---|---|---|
| Establish depth without glare | Adjacent Nightflow rows differ by **1.09:1**, while white on the base reaches **16.32:1**. [W1] | Opaque text wells, quiet dividers, independent focus rings. Normal text at least 4.5:1. |
| Keep the casting hand still | Wakfu names distinct field and fight widgets. Dofus declares 51-unit action cells and 60-unit item cells. [W2, D2] | Four spell centers move at most 1 CSS px on a mode change at the same viewport. |
| Turn equipment into a spatial task | Wakfu has 23 gear pictograms. Dofus separates socket targets, item grids and comparison content. [W2, D2] | From an open bag, select and equip a compatible look in two activations. No equipment dropdowns. |
| Make rewards credible | The local combat, store and crafting rules already fund a first purchase in Valdoria. [S4, S5] | Preview the price before spending. Reconcile all balances and next-battle stats on confirmation. |

**Scope.** Read-only local study on 19 December 2026. No Ankama application was launched, no browser or screen capture was used, and no proprietary media, fonts, source, story text or extracted archives were placed in the project. This is a design proposal. ADR-0016 remains the accepted Phase 4 baseline. The numbered specification below is original work for a future implementation.

## 1. Evidence and limits

**Observed** means a local setting, member name, header, serialized layout field or project definition. **Calculated** means arithmetic on those observations. **Interpretation** describes a likely user benefit or risk. **Proposal** assigns Solvane a new value or behavior. There are no measured play times, rendered pixel samples, audio auditions or player test results in this study. A shipped component may be dormant. A design unit or source image dimension does not establish a rendered size.

The source keys below locate each finding without reproducing the underlying files. Game paths are relative to `/Users/s/Library/Application Support/Ankama/Games/`. Unity **Data** means `Contents/Resources/Data` inside the named app. Project paths are relative to `/Users/s/orca/projects/Gaming`.

| Key | Read-only locator | What it establishes |
|---|---|---|
| R | `/Users/s/orca/projects/rea/package.json`, `scripts/rea.mjs`, `src/domain/javascript/` | REA 7.1.0, static parser and Electron analysis path |
| L1 | `/Applications/Ankama Launcher 2.app/Contents/Resources/app.asar`, `css/vendor.css` | Launcher bundle version 0.16.2. Semantic variables, type, radius and elevation scales |
| L2 | Same archive, `css/app.css` | Navigation, favorites, onboarding posters, themed titles, modals and interaction states |
| W1 | `wakfu/config.properties`, `themes/theme_Ymoka_Nightflow/theme.xml` and `theme/colors/colors.xml` within that theme | Provided theme, authorship, target version, colors and audio settings |
| W2 | `wakfu/contents/gui_jar/gui.jar`, chiefly `theme/images/{textures,pictos,itemsRarityBorders}`, `theme/fonts`, `icons`, `tutorial` and `miscellaneous/characteristics`. Also Nightflow's `theme/images` | Member names and image header dimensions only. No pixel sampling |
| W3 | `wakfu/contents/data/data.jar`, `chat.xml`, `shortcuts.xml`, `tutorials.xml`, `dayLight.xml`. Chat command names in `lib/wakfu-client.jar` | Input groups, view filters, tutorial parts, lighting keys and channel categories |
| V1 | `waven/Waven.app`, Data `ScriptingAssemblies.json`, `globalgamemanagers.assets` and `StreamingAssets/Audio/Banks` | Bundle version 0.23.7. UI component and sound bank names |
| V2 | Waven Data `StreamingAssets/AssetBundles/core/ui/`, especially `common`, `scenes`, `fight`, `tutorial`, `spells` and `equipments` | Unity object tables, grid settings, sprite border fields and color configuration |
| D1 | `dofus/Dofus.app`, Data `StreamingAssets/version`, `aa/catalog.bin` and `aa/StandaloneOSX` under StreamingAssets. Also `dofus/DofusContent/Content` | Release file 3.8.4.9, app plist 3.0.0.0. Addressable names, content families and local availability |
| D2 | D1 StandaloneOSX, `uielements_assets_all.bundle` and `uidarkstone_assets_all.bundle` | Visual trees, slot attributes, layout roles and sprite borders |
| D3 | D1 StandaloneOSX, `tss_assets_all.bundle`, Standard, MergedUSS and font variants | Serialized style values, element semantics and size pairs |
| T | `retro/Dofus Retro.app/Contents/Resources/app/retroclient/`, `styles`, `clips`, `data/tutorials` and `audio` | Retro wrapper plist 1.0.0. Legacy style and module organization |
| S1 | `docs/adr/ADR-0014*` through `ADR-0016*`, `crates/client-web/index.html` lines 206-263, 776-1048 and 1397-1713 | Phase 4 intent, layout, controls, media queries and dialogs |
| S2 | Same HTML, lines 2080-2116, 2210-2559, 2567-2650, 2685-2746, 3240-3310 and 3488-3517 | Input, chat, journal, preview, fitting, saves, altar and entry flow |
| S3 | `crates/client-web/src/{hud,input,audio}.rs`, `crates/client-web/src/world_state/tactics.rs`, `crates/kernel/src/lib.rs` | HUD bindings, input, cues, tactical selection and equipment data |
| S4 | `crates/sim-core/src/world/combat/{units,patrol,spells,forecast,turns,mod}.rs`, `crates/sim-math/src/lib.rs` | Battle stats, resistances, damage, resource refresh, loot and XP |
| S5 | `crates/auth/src/{economy,store}.rs` and `crates/server-zone/src/{auth_http,world_room}.rs` | Saved bonuses, recipe prices, party awards and battle entry |

### REA inspection receipt

The checkout exposes `rea` and `rea-agents` through `scripts/rea.mjs`. The default Node 22.22.0 failed its runtime check. Homebrew Node 26.13.1 passed that check and reported a missing compiled runtime. No dependency installation or build was made. I loaded the checkout's TypeScript modules in memory with cached TypeScript 5.9.3, Babel parser/types 8.0.4 and Zod 4.4.3. These differ from the lockfile. The results describe this source-module run only. A packaged release could produce different coverage.

The ASAR index contained **17,406 leaf entries** and **26 stylesheets under `css/`**. Read-only byte ranges fed REA's `parseJavaScriptSource` and `analyzeParsedJavaScriptStaticSourceSteps`, including its Electron pass. No launcher JavaScript ran. CSS values came from a separate declaration scan.

| Input | Bytes | REA status | Result used |
|---|---:|---|---|
| `electron-main.js` | 772,201 | partial | 5 static window findings, no inference about simultaneous windows |
| `preload/electron-preload.cjs` | 8,339 | partial | 2 bridge declarations |
| `preload/splash-preload.cjs` | 1,312 | complete | 1 bridge declaration |

ZIP directories, XML, PNG/TGA headers and selected UnityFS metadata blocks were read in memory. Unity counts come from object tables, type trees, named style fields and layout attributes. No asset export, client bytecode decompilation, network observation or runtime instrumentation was needed. Dofus had **26/26** local StandaloneOSX bundles and **212/212** local Data bundles with nonempty UnityFS headers. These denominators count files present. Download completeness and playability remain unknown. [D1]

### How to read the ratios

Calculated sRGB contrast uses linearized channels, luminance `0.2126 R + 0.7152 G + 0.0722 B` and `(lighter + 0.05) / (darker + 0.05)`. For transparency, blend channels over the stated backing in sRGB and round to 8 bits before computing. Ratios compare declared pairs or explicit test combinations. Shadows, gradients, antialiasing and the moving scene can change the result. A low row-to-row ratio is useful for grouping but cannot carry focus or selection alone.

### Local cross-check receipt

A second read-only `python3 -B` pass asserted the counts and selected fields against the installed files. It exited with status 0. Output follows.

```text
Wakfu | 208 color entries | 207 IDs | 32 Incarnam tutorial members
Waven | 82 Canvas objects | 54 grid records in common
Dofus | action 12 x 1 @ 51 | item list 7 x 4 @ 60 | 18 equipment IDs
Retro | 6965 item files | 966 spell files | 115 tutorial files
Launcher | 26 stylesheets | poster hover lift 4 px
```

## 2. Wakfu, from daylight to a single slot

### The theme is a layer over a larger interface

**Observed [W1-W3].** The installation names Nightflow as the provided theme. Its manifest credits Ymoka and the Wakfu team, gives theme version 2.0 and declares Wakfu 1.90 as its target. That target does not identify the running client version or prove the user selected the theme. The directory has **2 XML files and 56 PNGs**. The color file has **208 entries, 207 distinct IDs and 126 distinct literal values**. One repeated dark-row ID has the same value twice. Hex, alpha hex and normalized channel tuples coexist.

| Role in Nightflow | Observed value | Calculated or practical reading |
|---|---|---|
| Window, even row, odd row | `#1D2026`, `#1D2026`, `#24272E` | 1.09:1 between rows. The list reads as one surface. |
| General hover and light press | Both `#4A4F59` | 1.98:1 against window. Several scroll states share the base color. State art and shape must do additional work. |
| Main light, secondary, disabled | White, white at 70%, white at 70% | Main 16.32:1 against window. Secondary and disabled can coincide, so add a disabled symbol or reason. |
| Important text, objective, deck highlight | `#E7D2A6`, `#FFE186`, `#FFDD00` | 11.01, 12.72 and 12.12:1 on window. Separate emphasis roles even when the hues are close. |
| Health, action, movement, special resource | `#D82B45`, `#328DDA`, `#55AA55`, `#30CFA6` | 3.38, 4.63, 5.65 and 8.24:1 on window. Red works better as a fill with a separate readable number. |
| Tooltip fill, edge, link | `#443A19F2`, `#776D4CCC`, `#F4D89E` | Fill is 94.9% opaque. Over the window it becomes `#42391A` with 8.28:1 link contrast. Over pure white it becomes `#4E4425` with 6.96:1. |
| Range, path, path error, blocked sight | `#116FB8D9`, `#4BA839CC`, `#B02222BF`, `#141C2CBF` | About 85%, 80%, 75% and 75% opacity. Geometry on the board deserves its own visual vocabulary. |
| Fire, water, air, earth | `#FF9333`, `#99F9F9`, `#ED99FF`, `#C4DD1E` | A second set of stronger gradient colors exists. Keep saturated effects separate from text tokens. |
| Common, rare, mythic, legendary | `#FFFFFF`, `#12FF89`, `#E27A00`, `#D8EA00` | Rare green reaches 12.19:1 against the window. |
| Relic, souvenir, epic | `#A35EFF`, `#16AAFF`, `#FF5EBC` | Violet reaches 4.35:1 on the same base. Retain a light tier name beside the colored frame. |

### Construction and hierarchy

All sizes below are **source dimensions**. The hierarchy below is inferred from named families and inputs. Runtime grouping remains unverified. [W1-W3]

| Layer | Measured evidence | Design implication |
|---|---|---|
| Interaction | Three 1024 x 1024 sheet families, ordinary, second ordinary and selected, each with default, over, pressed and disabled variants. A smaller contextual family repeats four states at 100 x 59. | Selection persists through hover, press and unavailability. Test the cross-product of states. |
| Frames and titles | Five 134 x 134 ornate frame designs with five white counterparts. A 32 x 32 border, 64 x 64 medium window resource and headers at 360 x 48, 720 x 56 and 720 x 96. | Separate corner work, edge, fill and title band. A twofold width change need not double title height. |
| Buttons | Small primary, secondary and negative sheets at 36 x 150. Medium variants at 82 x 150. Large primary and negative at 114 x 214. | Shared sizes make actions interchangeable. Sheet height alone cannot identify target size or state count. |
| Persistent HUD | Menu and expansion each 40 x 308. Vitals 251 x 113, XP bar and backing 101 x 33. Minimap frame and shortcut family have their own resources. | Keep identity, navigation and progress visually stable. |
| Mode changes | World actions 162 x 42, fight actions 240 x 42, fight vitals 269 x 120. End-turn background 250 x 113, engraving 113 x 90 and a distinct button. | Fight action art is **48% wider at equal height**. The turn command merits a dedicated silhouette and feedback. |
| Chat | Background 20 x 20, bottom 320 x 42, distinct tabs, filter, channel plate and editor. Fourteen chat icons at 17 x 16. | Separate reading, filtering and composing. Give channel markers a fixed gutter. |
| Item information | Default and hover backgrounds both 308 x 202, hero background 416 x 334, 11 tooltip border sheets at 78 x 78 including spell and selector roles. Nine item rarity frames at 36 x 36 in both base and theme. | An item can keep the same interior while its frame conveys category or inspection state. |
| Equipment | 23 gear pictograms at 40 x 40 include left and right hands, paired rings, head, shoulders, torso, boots, cloak, bags and cosmetic roles. A separate inventory merge symbol and four colored socket ornament families exist. | Empty slots can teach anatomy. Twenty-three pictograms do not imply 23 simultaneously equipped items. |
| Typography | 19 TTF entries and 5 bitmap font descriptors. Names indicate bordered 11 and 16 variants and display variants 55, 80 and 90. Sans, bold and fallback families are present. | Treat condensed labels, vital numerals, display titles and fallback coverage as separate needs. These names do not prove paragraph sizes. |

**Measurement boundary.** Neither Nightflow XML file exposes window content insets, button hit boxes, nine-slice guides, inventory columns or paperdoll coordinates. The GUI archive's four XML members concern three frescoes and a package descriptor. The frame dimensions support a modular construction hypothesis. Actual border metadata is measurable in the Unity bundles in section 4. Solvane's padding and slice cuts in section 7 are proposed independently.

**Icon craft [W2].** Under the item and spell icon trees, 11,250 of 11,277 image headers (**99.76%**) and 1,160 of 1,165 (**99.57%**) respectively report 64 x 64. Fallback sizes include 32, 48 and 64. Eighteen HUD button strips are 24 px wide. The important distinction is between a small command silhouette and a painted object. A 64 px source reduced to 24 px retains just 37.5% of its linear size. Small internal marks can disappear even if the image is high quality.

**Chat and controls [W3].** One default window has two views, both targeting local chat, with **21** and **7** subscribed pipe IDs. The smaller set is wholly contained in the larger. Guild, party, private, trade, recruitment, vicinity and community appear among named command categories. Numeric pipe mappings were not established. The shortcut file has 133 entries in eight groups, 96 common and 15 fight. Forty item actions form ten number positions across plain, Shift, Ctrl and Alt layers. Four main bar choices and four additional bar choices exist. Tactical view, resistance overlays and ready/end-turn are separate actions. This supports a simple visible first layer with optional expert controls.

**Daylight [W3].** Four season records share eight keys. Blue night `#4D4D8F` at 0% and 17% gives way to white at 24% and 75%, warm `#C2946B` at 77% and 82%, then blue at 84% and 99%. These RGB values describe ambient light settings. Terrain luminance was not measured. A neutral plateau spanning 51 percentage points lets authored colors remain legible for much of the cycle. Test UI against the brightest and darkest backings, especially pale stone, sky and water.

## 3. Launcher 2, a discipline of surfaces and motion

**Observed [L1, L2].** The strongest reusable pattern is the split between quiet navigation, visible interaction and expressive game art. CSS theme branches vary. The table distinguishes declared variables from individual components.

| Surface or interaction | Measured declaration | Interpretation |
|---|---|---|
| Modal stack | Primary `#171717`, secondary `#262626`. Onboarding blends from secondary to primary by 87.611% in an 896 x 504 container. | The two solids differ by 1.18:1. White text reaches 17.93:1 and 15.13:1 respectively. |
| Secondary text | White with alpha `B2`. On `#262626` this resolves to `#BDBDBD`. | 8.06:1. Readable secondary text need not compete with titles. |
| Navigation | Ankama-specific branch goes from `#333333` to `#1C1C1C`, subnavigation uses `#292929`. System, main tab and subnav variables are 24, 88 and 48 px. | Separate global context, section and local controls. Do not assume every bar is simultaneously visible. |
| Games and favorites | Panel width settings 20, 146 and 390 px. Favorite targets 48 x 48, grab cursor, drag/drop states, 150 ms slot transition and 200 ms item movement. | A familiar target can remain recognizable while the panel expands. Keep reordering optional. |
| Tab status | Inactive opacity 0.7, active 1 in the measured tab branch, 6 px indicator, 8 px corner joins and 200 ms label transition. | Underline plus joined silhouette distinguishes current location from a passing hover. |
| Elevation | Confirmation and group cards use a 6 px downward, zero-blur black shadow at 40% with the 16 px reference root. A floating card uses 8 px down, 24 px blur at 40%. | A hard lip suggests a raised plane. A diffuse shadow separates a floating layer. |
| Onboarding poster | 90 x 128 px, small radius, rises 4 px in 150 ms ease-out with an 8 px down, 24 px blur shadow at about 45%. A character visual separately scales to 1.05 over 300 ms. | Motion is scoped to the object. CSS also contains transition-off paths. Avoid moving adjacent controls. |
| Accent exceptions | Themed ochre `#F6C55A`, emerald `#A5D907` and turquoise `#40E0D0` title variants. Another turquoise treatment uses `#07D9C8`. | First three against a test `#171717` give 11.14, 10.70 and 10.92:1. These accents belong to specific themed components. |

**Scale [L1, L2].** At a 16 px reference root, the declared rem ladder converts to **12, 14, 16, 18, 22, 24, 28, 32, 36, 48 px**. Radius steps include 1, 2, 4, 8, 12, 16, 20 and 24 px. Small, medium and large spacing convert to 12, 16 and 20 px. Barlow Semi Condensed is a recurring text fallback, Barlow Condensed a heading fallback, and Abril Fatface appears in display roles. The takeaway for Solvane is hierarchy through letter width, weight and spacing. Use system and project-owned faces.

## 4. Two Unity clients, two ways to organize complexity

### Waven

**Observed [V1, V2].** Both Unity UI and UIElements appear in assembly metadata. The more convincing evidence for Canvas-based UI is in the serialized objects themselves. No loose USS, UXML or TSS files were found in the Data tree.

| Sample | Measurement | What it supports |
|---|---|---|
| Shared UI | 82 Canvas, 5,522 RectTransform, 3,511 CanvasRenderer and 278 CanvasGroup objects in `common` | Reusable controls and groups. Counts span packaged content and do not estimate active draw calls. |
| Scene and tutorial UI | `scenes` has 17 Canvas and 888 RectTransform objects. `tutorial` has 7 and 147. `fight` has 69 sprites and zero Canvas objects. | Tutorial presentation is separately packaged. The fight asset file alone cannot explain the fight HUD. |
| Grid rhythm | Of 54 grid layout records in `common`, 17 use 93 x 93 cells with 4-unit gaps. Six use 150 x 150 with the same gap. | The smaller gutter is 4.3% of cell width. Increase the cell when the content changes before inflating every margin. |
| Matched variants | Spell and equipment refund sections use 138-unit squares, seven fixed columns, gaps of 10 and padding of 16 on the sides and 6 vertically. Mobile variants use 170-unit squares with the same gaps and padding and a flexible constraint. | This measures the refund view. Live deck size remains unknown. Fixed surrounding rhythm can survive a layout change. |
| Slicing | 78 of 658 shared sprites carry nonzero border values. An 84 x 84 example reserves 38 on each side, leaving 8 x 8. A 48 x 31 example reserves 18 left and 17 right with zero vertical cuts. | A frame and a horizontal cap need different stretch rules. A nonzero border alone does not prove a specific draw mode. |
| Rarity | The ordinary and mobile upgrade-detail settings agree on common `#9F8777`, rare `#4ECEDF`, Krosmic `#F170E3` and infinite `#FFD658`. | Rarity stays stable across layouts. Element symbols and state sprites are separately referenced. No complete Waven element-to-hex table was established. |

**Interaction reading [V1, V2].** Named component families distinguish a deck editor, build filters, inventory selection, spell, companion and equipment lists, a stat layout, a deck tooltip and slot modifications. Fight metadata separately identifies a hand, turn timeline, cast feedback, path feedback and targeting. Tutorial names distinguish initial spells, companions and a first spell upgrade. This is strong evidence for dividing **build, inspect, play and teach**. It does not determine the live hand count, draw odds, card order or exact tutorial sequence.

**Transfer.** Compare a prospective choice against the active build in one place. Keep cost, element and effect in the same relative positions during planning and casting. Put collection filters and detailed totals in the preparation view. During a turn expose valid targets, cost remaining, expected result and the next actor. Solvane's fixed four-spell kits already support this split without a card draw system.

### Dofus 3

**Observed [D1-D3].** The addressable catalog returned 705 UXML, 278 USS and 33 TSS filename matches. These are references, including repeated style names. The UI elements bundle independently contains 695 visual-tree records and 1,183 style records including inline styles. UI Toolkit is directly evidenced. Canvas components also exist. Packaging separates UI elements, dark stone, themes, title screen, icons and multiple 1x/2x families. External content separates data, five locale files, maps, characters, audio and pictograms.

| Inspected layout | Authored fields | Ergonomic interpretation |
|---|---|---|
| Action bar | 1 fixed row, 12 fixed columns, item size 51, slot gap 2 | Dense, predictable reach. If the gap is applied once between cells, the run spans 634 units before frame or paging. |
| Item list | 7 fixed columns x 4 fixed rows, item size 60 | 28 visible template positions. The action cell is 85% of this item width. Capacity and scrolling are separate questions. |
| Equipment inspection | Another grid uses 7 x 10 at size 60. The equipment component has 18 distinct numbered slot IDs, including weapon, shield, left ring and right ring targets. | Distinct contexts reuse a cell size while changing vertical extent. Sparse IDs should not be turned into a contiguous count of gameplay slots. |
| Item tooltip | Image, identity, level/category, set, weapon conditions, structured stat blocks, weight, price and a comparison shortcut | Start with identity and the equip decision. Keep trading details lower in the reading order. |
| Spell list and tooltip | Search, filters, level display, two spell containers, cast conditions, rank, zone and a bar-placement shortcut | Offer a direct path from reading a spell to placing it. Only expose placement if the game actually supports it. |
| Tactical UI | Separate life, timeline, current turn, end-turn time gauge, result summaries and detailed stat views | Split immediate action, upcoming risk and retrospective analysis. |
| Character, help and chat | Simple and detailed stat containers, remaining points, stat graph, tutorial step label, chat list/input and add-channel control | Progressive detail can share one source of truth. |

**Nine-slice evidence [D2].** Twenty of 236 sprites in the UI elements bundle and six of 588 in the dark-stone bundle have nonzero borders. Four UI examples use 31 left/right and 10 top/bottom. One 95 x 32 source leaves a **33 x 12** stretch region. A 64 x 64 dark-stone example reserves 27 left, 27 bottom, 24 right and 23 top, leaving **13 x 14**. Do not impose symmetric cuts on asymmetric art. The low share also argues for spending ornament selectively.

**Theme and text evidence [D3].** The catalog combines **11 theme names x 3 text sizes**. Each size sheet contains 35 paired size and line-height entries. Small spans 11 to 22 units, medium 11 to 26, large 14 to 26. The pair 12/14 occurs 14 times in small. Large includes 16/20 and 18/22 five times each. These are authored units. The lower bound grows while some maxima stay fixed, a useful alternative to scaling every panel uniformly.

| Serialized style role | Observed value | Calculated reading on Standard dark |
|---|---|---|
| Standard dark and medium | `#1B1D32` and `#3D405C`, with separate 80% and 97% dark variants | 1.64:1 between solids |
| Standard highlights | `#F0FF4F` and `#B6B3E6` | 15.08:1 and 8.34:1. Primary also has 80%, 50% and 25% variants. |
| Primary button, hover, press | `#8CA800`, `#8EA424CC`, `#CFD95ECC` | State changes include opacity as well as color. Test the composite on its real backing. |
| Alternate primary highlights | Gold and Steel `#FFD194`, Emerald Mine `#96F8D6` | A skin changes emphasis without changing the role. |
| Air, earth, fire, water | `#ADFF45`, `#C95A00`, `#FF5454`, `#66E0FF` | Earth reaches 3.90:1 and its light partner `#DEB89A` reaches 9.01:1. Keep separate art and label variants. |
| Positive and negative | `#90E052` and `#FF8080` | Stat direction has an independent palette. A red fire spell can still yield a positive change. |

Air is violet in Nightflow and green in this Dofus sheet. Rare is green in Nightflow and cyan in Waven. **There is no single Ankama color dictionary to transplant.** Consistent use within a title matters more than any particular hue.

### Dofus Retro as a control

**Observed [T].** The wrapper contains a Flash-oriented client with loader and preloader, two module SWFs, separate effects and music, and distinct clips for items, spells, states and points. Filename counts are 6,965 item SWFs, 966 spell SWFs and 115 tutorial SWFs. Multiple files could serve one object or lesson. Six legacy style files include Verdana alert sizes 9, 11, 13 and 15 with `#514A3C` text. Tips declare 11 px body text. Another sheet groups 12, 35, 40 and 45 with `#453B29`. No backdrop or main HUD geometry can be established from those styles alone.

**Interpretation.** Role-specific pictograms and bounded type hierarchies can outlive a renderer. Carry that discipline forward. Tiny legacy text is a poor target for modern touch and high-density displays.

## 5. Entry, play and progression

This **functional comparison** groups equivalent player decisions. Entry paths, geography and pacing can differ by title.

| Moment | Local evidence | Player question to resolve |
|---|---|---|
| Login and recovery | Dofus login and mobile login layouts. Launcher loading, splash and onboarding groups. [D1, D2, L2] | Which account is active, and can I recover from failure without restarting? |
| Server | Dofus has search, filters, server cards, empty/error states and a characters-only filter. Wakfu has distinct online, unavailable and version-mismatch tokens. [D2, W1] | Where are my heroes, and why is a destination unavailable? |
| Roster and creation | Dofus includes server switching, a character grid, creation action, class summary, spell preview and color/style controls. Waven names hero and weapon selection surfaces. [D2, V1] | What will this hero do on the first turn? Can I back out safely? |
| Starter area | 32 Wakfu Incarnam tutorial entries cover movement, compass, interaction, harvesting, placement, line of sight, facing, casting, turn passing, equipment and level-up. A separate data XML has 9 tutorials with 21 enabled parts. [W2, W3] | Which action can I perform here, and what visibly changes? |
| First hub | Dofus has an Incarnam bank. Waven has Astrub ambience, NPC and music banks as well as separate tutorial banks. [D1, V1] | Which route opens after the lesson? The files do not establish an Incarnam-to-Astrub route shared across games. |
| Repetition | Wakfu names elemental damage and resistance, range, melee, area, critical, backstab, tackle and dodge roles. Dofus data separates characteristics, XP mappings, spell levels, spell variants, quest steps and rewards. [W2, D1] | Can I predict the effect of this point, spell or reward before committing? |

**Balance reading.** Separate offensive mastery, target resistance, positional modifiers and final outcome. The installations expose the categories. No foreign damage coefficients, progression curves or server rules were inferred. An element should answer a tactical question such as which of two affordable actions changes this turn's result. Solvane can teach that with its own forecasts.

**Audio reading.** Wakfu routes GUI, combat, music, general effects and footsteps separately. Its configuration gives GUI 97, fights 100, music 82, SFX 62 and foleys 100. These settings are neither decibels nor measured loudness. Waven has distinct general UI, map menu, tutorial effect, voice and combat-related banks. Dofus separates UI and fight banks. Retro separates effects from music. [W1, V1, D1, T] Use this separation to let a short confirmation survive a loud battle and to let players mute it independently.

## 6. Why Phase 4 can feel inexpensive

This diagnosis compares accepted intent with the current source. No usability trial took place. Preserve the existing Order seals, spell art, preview rig, semantic buttons, localized labels, journal milestones, tactical forecasts and save rollback.

| Priority | Observed in Solvane | Likely player experience and remedy |
|---|---|---|
| P0. Trust | `heroSheet` fills world HP to a locally calculated maximum of 120 + 15 per level after the first, plus charm HP. Battle entry uses 140 + 12 per level after the first, plus the saved bonus. [S2-S5] | A full bar changes meaning at the first encounter. Use one authoritative maximum and distinguish readiness from current battle health. |
| P0. Gear | A 100 px tall SVG reflects four sockets. The sheet clones the fitting form's four selects, each with empty plus three pieces. A change immediately saves. Inventory is another dialog containing currency, material counters and charm chips. [S1, S2] | The player edits a form and has to remember the old look. Give the preview physical targets, keep the bag visible and compare before saving. |
| P0. Input | World digits 1-4 trigger emotes, combat digits select spells. Rust associates combat Escape with action 5, which can send retreat. A capture-phase web handler also intercepts Escape for overlays. [S2, S3] | A mode change can turn a familiar gesture into a costly one. Define one owner per state. The overlapping handlers merit a regression test. Actual key delivery was not observed. |
| P1. Hierarchy | Nine world containers share the same paper, 1 px gilt border, 18 px default radius and layered binding shadows, with local overrides. A 324 px hero frame competes with a 214 x 256 atlas, quest rail, utility controls and footer groups. [S1] | Equal-weight frames make passive information look clickable. Use strong metal only at a decision point. Keep paper for longer reading. |
| P1. Contrast | Ink `#1A2538` against paper stops `#FFF8E4` and `#F8E6BF` gives 14.50 and 12.49:1. But 10 px gauge text `#FFFDE8` over the XP gradient's light and middle stops gives 1.25 and 2.46:1 before shadow. The bright health stop gives 2.06:1. [S1] | The ordinary text is already strong. The most volatile numbers need an opaque backing independent of fill length. |
| P1. Muscle memory | Field spells are 48 px medallions with 13 px gaps and native title strings. Clicking any opens the book. Six 43 px menu buttons sit separately. Combat hides both field groups and introduces a three-column bar up to 928 px, 52 px medallions and a richer focus tooltip. [S1, S2] | The field teaches a different action and position. Retain the same centers and inspection model. Change the legal action with the mode. |
| P1. Scale | At widths up to 900 px menu buttons become 32 x 34 with 19 px art and 9 px key labels. At 455 px or below width can fall to 26 px. [S1] | Dense rows lose precision first. Hide secondary commands behind one labeled button before shrinking primary targets. |
| P2. Guidance | Four milestones combine a per-character local dialogue flag, a sum read from the satchel DOM, XP/level/currency as a victory proxy and owned charms. Every unfinished objective can appear. [S2] | Existing players may receive confusing guidance after a refresh or profile switch. Track a confirmed event once, show one next action, keep the journal complete. |

The most instructive difference is **where detail is concentrated**. Solvane already spends several shadows on passive containers. A quiet socket that lights only for a compatible item would convey more information than another permanent gold outline.

## 7. Solvane UI/UX Upgrade Specification

Design targets below are **original proposals**. Current gameplay values are identified by their source keys. Pixel values are CSS pixels at the default UI scale. Keep the existing Sun-Ink identity. Use the bell at Valdoria as the recurring motif. A single cut in the dock's upper rim holds a small brass striker. At the start of the player's turn it moves once to meet the rim, then stays still. The same cut points to the chosen socket in the fitting view. Keep it out of body text and ordinary rows.

### 1. Make one authoritative player summary

- Resolve level, maximum HP, combat resources, Lock, Dodge, damage bonus and applied charms from the validated character and shared simulation rules. Bind both world and sheet to that summary. Use the battle snapshot for live HP, guard, resources, status and turn ownership. Outside combat, label a full preparation value **Max HP**.
- Regression fixtures without bonuses must read 140 at level 1 and 152 at level 2 on both surfaces. A level 1 hero with the current Valdoria Sun-Charm should read 160 and +5% damage. Test the next battle after forging and after reconnect. Do not edit the combat formula to match the old display. [S4, S5]
- Preserve the current server-validated loadout order, helm, weapon, offhand, cloak. A zero value empties the corresponding socket. The 12 catalog pieces are appearance choices. Keep materials, permanent charm unlocks and cosmetic selections as distinct data types. [S1-S5]

### 2. Define light, surface and color roles

| Proposed token | Value | Use and calculated contrast |
|---|---|---|
| `ink.deep` | `#111C26` | Recess, outer silhouette, dark label on luminous actions |
| `slate.base` | `#192B36` | Default dock, tooltip and opaque gauge readout |
| `slate.raised` | `#253C46` | Active panel and button face, 1.26:1 against base |
| `slate.over` | `#38515B` | Hover face. Also change edge or shape. |
| `edge.strong` | `#88A0A3` | Essential boundary, 4.19:1 against raised and 3.05:1 against hover |
| `type.main` | `#FFF4DC` | 13.35:1 on base, 10.60:1 on raised, 7.70:1 on hover |
| `type.support` | `#C2D3D0` | 9.39:1 on base, 5.42:1 on hover |
| `type.quiet` | `#9FB6BC` | 6.87:1 on base and 5.45:1 on raised. Switch to support on hover. |
| `brass.action` / `brass.glint` | `#F3C173` / `#FFE2A3` | One primary command and a narrow top glint. Deep text on brass gives 10.42:1. |
| `enamel.selected` / `focus` | `#70E0CB` / `#BDF9EF` | Latched state and keyboard ring. 7.29 and 9.90:1 on raised |
| `error` | `#FF8F86` | 6.61:1 on base. Always include a reason and a symbol. |
| `hp` / `ap` / `mp` / `ley` | `#FF8384` / `#8BC8FF` / `#B3DB83` / `#D5AEFC` | Heart, facet, boot and spiral. 6.13, 8.20, 9.29 and 7.84:1 against base |
| `paper.page` / `paper.ink` | `#FFF4DC` / `#111C26` | Journal, signed rewards and creation summaries, 15.79:1 |

Use Solar `#FFAC64` with a ray, Tide `#71D5F2` with a wave, Gale `#D4BCFF` with a split feather and Root `#ABCF73` with a forked sprout. Give the element a top-left notch, the stack count a bottom-right well and equipped status a bottom-left clasp. Rarity, if supported by future item data, gets an outer tick count and written tier. Leave it absent for unranked items. Never assign quality by price or element.

### 3. Build frames that survive resizing

- Construct original geometry on a 4 px grid. Use a 64 x 64 reference frame with 16 px protected corners, 32 px middle spans and a 32 x 32 center. Scale corners only with UI scale. Stretch each side along one axis, use a plain opaque center and preserve a 48 px minimum framed dimension. For small controls use a separate 32 x 32 master with 8 px cuts. Never stretch a circular seal.
- Light from the upper left. Outside to inside, use a 1 px deep keyline, a 1 px upper glint at 55% brass, a 2 px lower dark return and a 1 px inner shadow. Reverse upper and lower values for empty sockets. Keep text at least 8 px inside the last bevel. Limit carved details to the two dock ends and the active striker. Separate adjacent list cells with one divider.
- Window outer padding 24, title band 52, group separation 16, row gap 8, label-to-value gap 4. Compact padding 12, title band 44. Dock shadow 0 down 3, blur 0, black 42%. Floating tooltip 0 down 8, blur 20, black 36%. Modal 0 down 16, blur 40, black 45% over a 42% deep scrim. No world blur during tactical aiming.
- Check empty, minimum, double-width and long localized frames at 1x and 2x density. Reject stretched corners, hairline gaps, double borders between siblings or embossed paragraphs.

### 4. Standardize type, pictograms and states

| Role | Size / line height | Face and weight |
|---|---|---|
| Journal or creation title | 28 / 34 | Existing system serif, 700 |
| Window title, hero name | 21 / 26 | System serif, 700 |
| Section heading or action | 16 / 22 | System sans, 650 |
| Prose, chat, item description | 15 / 22 | System sans, 400 to 500 |
| Gauge number, cost, delta | 14 / 18 | System sans, 700, tabular figures |
| Key hint, quantity | 12 / 16 | System sans, 650, never the sole instruction |

Offer 100%, 115% and 130% text settings independently of icon size. Reflow before clipping. At 130%, move the descriptive line into a wrapping panel and keep primary numbers visible. Use platform CJK fallbacks and at least 1.5 line spacing for Japanese prose. Allow 40% label expansion in test fixtures across EN, FR, ES, PT and JA. Keep a full accessible name for truncated player names.

Draw command glyphs at 24 with 2 px principal strokes, at least 2 px negative gaps and a 2 px safe margin. Use 32 for empty socket silhouettes, 40 for objects in 56 cells and 48 for painted spells. Keep one dominant shape, one light edge and one dark occlusion edge. Check silhouettes in grayscale at 24, 32 and 48. A label must remain available by focus or tap. Use only Solvane-owned or newly designed art.

| State | Visible contract | Timing |
|---|---|---|
| Rest / over | Quiet raised surface. Hover brightens the top edge and lifts the art 1 px inside a stationary target. | 100 ms out, 80 ms return |
| Press / selected | Depress art 1 px and reverse bevel. Selected keeps a 2 px teal inset and a triangular notch even after pointer exit. | 55 ms press, 100 ms settle |
| Focus / unavailable | 2 px pale ring with 2 px dark separation. Unavailable keeps a readable cost and shows a lock with a specific reason. | Immediate |
| Pending / accepted / rejected | Moving dot beside the affected socket, then a clasp or an inline error and restored state. Never announce success early. | Pending immediately, 140 ms settle |
| Reduced motion | Replace striker travel, scale, shimmer and lifts with a static mark plus text. | No movement |

### 5. Unify the bottom dock and cap world occlusion

Use one centered frame, 16 px above the safe bottom edge on desktop. Reserve its footprint across field, placement, active turn, enemy turn and results. The client can keep separate DOM bindings for mode-specific controls. Exactly one set is visible and focusable at a time.

| Available layout | Outer box | Inside geometry, left to right |
|---|---|---|
| Desktop, at least 1200 x 800 | 960 x 104 | 16 padding, 300 identity/resources, 16 gap, 296 spells, 16 gap, 300 commands, 16 padding. Four 68 x 72 targets with 8 gaps. |
| Compact, width at least 944 when desktop does not fit | 912 x 96 | 12 padding, 284, 12, 296, 12, 284, 12 padding. Same spell centers relative to screen center. |
| Tablet, width 752-943 | 720 x 88 | 12 padding, 208, 12, 256, 12, 208, 12 padding. Four 58 x 64 targets with 8 gaps. Keep three commands plus More. |
| Narrow, width 360-751 | 344 x 116 | 8 padding, two 46 high rows with 8 between. Top row holds identity, resources and menu. Lower row has four 48 wide spells with 6 gaps, 8 separation and a 110 wide context command. |
| Below 360 | Available width minus 16 | Retain four 44 wide targets with 4 gaps. Put the turn command on the first row. Allow a third row if the top line cannot fit. |

At desktop the horizontal spell-center offsets are **-114, -38, +38, +114** from screen center. At 1440 wide these are x = 606, 682, 758 and 834. Reserve the same boxes in placement and waiting states. On short landscape displays collapse the upper rail and utility labels first. Respect safe areas and re-evaluate the layout against available space after text scaling.

| Mode | Left | Center | Right |
|---|---|---|---|
| Explore | 56 px Order seal, name, maximum HP, XP, chat latch | Four illustrated spells with inspect affordance. Click opens the matching focused entry. | Six 44 px controls, 6 px gaps and 3 px end insets. C, I, K, J, M, Esc. |
| Placement | Same seal, readiness and ally count | Keep previews visible, casting disabled with reason | Starting tile status and Ready |
| Own turn | Current HP, shield, AP, MP, Ley | Digits 1-4, prices and selection notch | Actor and round, prominent End Turn, separate guarded retreat |
| Enemy turn | Same values and queued status changes | Inspection stays available. Hide casting emphasis. | Show acting unit and waiting state. Disable End Turn. |
| Result | Freeze final values until receipt | Retain the four positions behind the result | One Continue action returns to the previous field state |

**Screen-space budget.** Sum enclosing rectangles for persistent components and the one contextual prompt, counting each once. This conservative budget excludes shadows, intentional dialogs, expanded chat and temporary inspection. Keep the central 60% of width by 55% of height clear of permanent chrome. Reframe the tactical camera inside the available playfield so every corner of the 9 x 9 board remains selectable.

| Reference | Boxes besides the dock | Calculated coverage | Ceiling |
|---|---|---:|---:|
| 1440 x 900 field | Atlas 208 x 184, objective 208 x 108, location 232 x 56, prompt 184 x 44 | 181,664 px², 14.02% | 15% |
| 1280 x 720 field | Atlas 176 x 152, objective 176 x 88, location 200 x 48, prompt 184 x 44 | 147,488 px², 16.00% | 17% |
| 1440 x 900 fight | Two opponents 224 x 64 each, timeline 280 x 48, ally 160 x 56, forecast 180 x 56 | 160,992 px², 12.42% | 15% |
| 390 x 844 field | Location 128 x 44, map latch 112 x 44, objective or prompt 160 x 44 | 57,504 px², 17.47% | 19% |

Attach chat above the left end, 320 x 216 when expanded on desktop. Collapse to the dock latch on tactical entry, preserve draft and scroll position and restore on return. World and Region are views of messages. Log contains events and has no composer. Preserve the existing 16 px follow threshold and 100-event local cap. Never imply that a display filter restricts who receives a message. Put FPS and round-trip detail behind diagnostics. Display a compact connection warning only when action is needed. [S2]

### 6. Replace both equipment forms with one slotted workspace

**C** opens on the equipped look. **I** opens on bag contents. Both routes use the same dialog, preserve filters and scroll when switching, and restore focus to the invoker on close. The fitting studio reuses the same socket picker in draft mode. No select, faux dropdown or sequential carousel for equipment in any route. Language and other unrelated settings keep their current controls.

| Desktop layout | Geometry and content |
|---|---|
| Outer window | 1088 wide, 24 padding, 16 between columns. Inner width 1040 = 304 + 16 + 428 + 16 + 276. Height up to the smaller of 680 or available height minus 32. Header and action row stay reachable. |
| Left, 304 | A 304 x 320 stage with the user's own hero. With origin at stage top left, center 56 px targets at helm (152, 32), weapon (36, 152), offhand (268, 152), cloak (152, 288). Hero faces the viewer, so the hero's right hand is on screen left. Put the name and summary below the stage. |
| Middle, 428 | Gear, Materials and Charms tabs. Seven 56 px cells with six 6 px gaps per row. Up to five visible rows with independent scroll. Currency and regional seals sit in a wallet strip above the grid. |
| Right, 276 | Pinned details and comparison. Fixed action footer with Equip, Remove or View Recipe as appropriate. Never place a hover popup over the selected target. |

Use the existing project-owned rig in preview mode if a separate view is already safe. Otherwise use the existing layered SVG enlarged inside the stage with operable HTML slots. Never move the live hero to render a fitting preview. Dim unrelated sockets, keep compatible ones outlined and draw a short link from selected cell to destination only while deciding.

**Content contract.** Initially populate Gear with the 12 valid looks grouped by compatible socket, marking worn pieces in place. A worn item is one catalog entry. Remove belongs on the socket. Materials show the three live resource counts. Charms show owned permanent bonuses and a route to available recipes. Provide All and Compatible filters and a clear reset. Unused grid area is quiet space. Do not invent item ownership, random drops, capacity limits, rarity or stat increases. Keep the existing satchel count bindings alive through the transition. [S1-S5]

**Interaction contract**

1. Select an item to preview its destination and pin its comparison. Equip is a second activation. Alternatively drag a piece to the compatible target or select a socket to filter candidates. Releasing outside or over an incompatible slot cancels with no write. Dragging must have an equivalent tap and keyboard path.
2. Use one tab stop per grid, arrows to traverse, Home/End within the row and Enter to pin. Tab reaches the primary action, Enter confirms. On touch, first tap pins. Provide an explicit Remove action. Escape cancels a preview before closing the window.
3. On explicit confirmation submit one complete, validated four-slot selection through the existing character save path. In fitting, commit only on Save. Disable conflicting writes while pending. Reconcile the returned hero, socket art and world model together. A rejection restores the last confirmed appearance, retains the selection and explains the failure. Ignore late responses from another character or session. After uncertain delivery, reload the saved state before retrying.
4. Below 1120 px use a 304 + 16 + 428 layout with 20 px side padding and a comparison drawer under the grid when 788 px fits. Below that, show a persistent row of four sockets, a toggleable preview and the grid. Use 48 px cells with 6 px gaps and as many whole columns as fit. At 390 px a 358 px window with 12 px side padding fits six columns. Reserve space for the pinned sheet so the selected row can scroll above it.

**Comparison anatomy.** A transient tooltip waits 180 ms on pointer dwell, opens immediately on keyboard focus, stays within a 12 px viewport margin and flips sides before covering its source. Dismiss on Escape, leave or loss of focus unless pinned. Keep transient content read-only. Place focusable commands in the pinned panel. List identity and slot, current versus candidate, signed changes with units, tradeoffs, restrictions, then action. Announce a summary once. Do not repeat it for every hover frame.

| Real scenario | Primary line | Detail and action |
|---|---|---|
| Replacing a helm | Current look beside preview | Appearance only. Combat stats unchanged. Equip or cancel. |
| Empty cloak target | Back socket empty | Show compatible cloaks, preview the selected silhouette, then Equip. |
| First Valdoria Sun-Charm, level 1 | Max HP 140 → 160, damage bonus 0% → 5% | Permanent unlock. Show price, balance after purchase and route to altar. No socket change. |
| More protection but lower mobility in a future stat-bearing item | Compare aligned old, new and signed difference columns | Use directional arrows, a short label and consistent units. Never collapse tradeoffs into one green score. Hide this case until the server supplies those stats. |

### 7. Make every turn explainable

**Current foundation [S3, S4].** Six playable Orders have four fixed spells each. Heroes start with 6 action points (AP), 3 movement points (MP) and 6 Ley Points (LP). The turn refresh restores 6 AP and 3 MP and replenishes one LP up to its cap. Spell effects include direct damage, guard, healing, teleportation, push and cross-shaped area damage. A player should see what they can spend now and which resource replenishes slowly.

| Surface | Required behavior |
|---|---|
| Spell tile | Preserve artwork and index. In combat show key, AP and nonzero LP in separate wells. Gray the art of an unaffordable spell, keep the cost readable and state the shortage on inspection. |
| Book and preview | K opens all four fixed cards, with selected card, range, target type, zone, cost and effect. Keep order stable. If configurable decks arrive later, add a candidate list and proposed totals alongside the same four slots. Validate before saving. |
| Aiming | Valid tiles have a cool inset, blocked lines have diagonal bars and an obstruction marker, legal centers use brackets, area uses a boundary and forced movement has a landing arrow. Keep footprints distinct from team and element colors. |
| Forecast | Show expected loss, shield absorption when available, resistance contribution, facing and separately applied collision. For a multi-target attack give the total and per-target breakdown. Invalid cells state why. Inspection never sends a cast. |
| Resolution | Preserve existing second activation for a selected self-cast and label it. A selected targeted spell can be cancelled. Await the authoritative result before updating committed resources. During playback keep inspection available and prevent another command. |

**Worked balance check.** The current Bell Hound has +15% Solar, -15% Tide and 0% Gale and Root resistance. Against a full-health, unshielded target, a hypothetical neutral-facing 24-power hit after offensive modifiers yields **20 Solar, 27 Tide or 24 neutral** after truncation. This isolates the modifier. Available attacks vary by Order. The simulation applies facing before resistance and limits the loss to available guard and HP. Resistance is bounded from -50% to +75%. A forecast can correctly suppress a modifier that did not change actual loss. Show raw resistance in the target inspector and realized change in the preview. [S4]

Avoid a second client damage formula or an invented elemental mastery progression. If a later system grants mastery, display outgoing bonus and incoming resistance in distinct columns by element, show the next point's effect on a sample legal action and use the shared rules for every preview.

**Routing rule.** Preserve WASD, Q/E and F. Digits 1-4 mean emotes only in exploration and spells only during active combat. Show the digits on the matching controls only. Space means Ready or End Turn as labeled. Capture input in this order, text composition and editing, open dialog, pinned comparison, selected targeting, then current mode. Within a dialog dismiss the innermost active layer first. Escape must never submit retreat. Use a separate labeled retreat action and confirmation. A key held across a transition requires release before it can commit.

### 8. Pace a starter island around one earned decision

Treat Valdoria's existing shrine, gathering area, roaming patrol and Tally Altar as the starter island experience. This avoids a new map dependency. Use Incarnam as a reference for a bounded lesson and Astrub as a reference for opening into a social hub. The following times are **playtest targets**, measured from first interaction with login, excluding downloads, external sign-in and network waits. Returning characters may skip completed lessons.

| Elapsed target | One decision | Feedback and recovery |
|---|---|---|
| 0:00 to 0:30 | Sign in or use the existing guest route. Choose a realm. | Keep identity visible. Mark the preferred realm, existing hero count and availability. On failure retain the selection and offer Retry. |
| 0:30 to 1:30 | Select a hero or create one. | Focus the last used hero. For an empty roster, emphasize Create. Show one defining action and a short role description before optional dyes. Back preserves the draft. |
| 1:30 to 2:30 | Move to the Bellkeeper at Valdoria Shrine and interact. | Highlight one nearby destination. Fade movement help after success. Offer the same instruction in the journal. |
| 2:30 to 4:00 | Harvest three resources and inspect the satchel. | Each confirmed pickup updates a single counter. On the third, pulse I once. Let the player try a look without making it a progression gate. |
| 4:00 to 7:00 | Approach a patrol, place, inspect a legal spell, cast and end a turn. | Teach one concept per action. Show line of sight only when relevant. On defeat, retain earlier steps, explain the last failed decision and offer a retry. |
| 7:00 to 9:00 | Read the reward and choose whether to forge. | Link the affordable recipe to the altar. Preview permanent benefit and remaining funds. If skipped, leave a journal pin. |
| 9:00 to 10:00 | Choose another patrol or follow a route toward Solmere. | Release the guided objective. Show a map destination, local chat and a clear return path. Avoid another compulsory modal. |

**The first purchase already works on paper [S4, S5].** From zero, a Valdoria victory awards 45 XP, 25 Sunmarks and one regional Vault Seal. The first Valdoria recipe costs 20 Sunmarks and one matching seal. The projected balance is **5 Sunmarks, zero local seals and 45/100 XP**. At the same rate three victories cross the first level threshold with 35 XP carried. The next threshold is 200. Present the first forge as an immediate choice before level-up. Do not award extra currency or assume a reward on defeat.

Record durable milestone completion from confirmed talk, cumulative harvest, victory and unlock events scoped to the character. Until that is supported, distinguish session hints from saved progress. Restore the next incomplete step on reconnect. A decrease in wallet or material balance must never unlearn a completed lesson.

### 9. Give sound and motion a precise job

Use the project's existing gesture-unlocked audio and mute state [S3]. Design original synthesized cues. All times are design targets.

| Trigger | Sound and motion | Silent equivalent |
|---|---|---|
| Inspect or hover | Silent. One edge lift. | Focus frame and label |
| Valid socket drop | A 45 ms dry click on placement, then a soft 120 ms two-note resolution only after acknowledgement | Pending dot, then clasp and visible confirmation |
| Invalid action | One muted 80 ms tap at most once per 300 ms | Reason beside target, no camera shake |
| Own turn starts | A single 220 ms bell partial with 140 ms striker travel. No looping alarm. | Upper rim notch, actor label and resource refresh |
| Victory or forge | One 350 ms chord after receipt. Suppress overlapping pickup ticks. | Stable ordered receipt, newly available action and updated balance |

Prioritize turn and error cues over repeated pickups. Allow UI, ambience and combat gain controls under the master. Never make timing, color or hearing the only way to distinguish a legal action.

### 10. Deliver in testable increments

| Order | Implementation scope for a later task | Exit evidence |
|---|---|---|
| A. Trust and input | Share the authoritative summary, reconcile receipts, give modal and battle input a single owner | Level 1, level 2 and charm fixtures agree. Esc never retreats. No text entry moves or casts. |
| B. Visual system and dock | Introduce the palette, scalable frame, type ramp, shared dock geometry and distinct modes. Preserve IDs used by Rust and stable spell ordering. | Rectangles meet the table budgets. Spell-center drift at most 1 px per mode change. No overlap with board, ally or turn command. |
| C. Equipment and inventory | Share one socket picker across C, I and fitting. Implement preview, comparison, remove, conflict handling and focus return. | All four sockets x all three variants plus empty tested. Zero gear selects. Exactly one save on confirm, zero on cancel or invalid drop. |
| D. Guided play | Connect the journal, cue priorities and first forge to confirmed progress. | New, returning, defeated and reconnecting players can resume. One victory receipt and one charge per successful unlock. |

Keep UI state in the client. The existing world path uses typed `WorldClientIntent` and battle snapshots in `crates/proto/src/world.rs`. Use current authenticated character and craft operations for persistent changes. Keep simulation and pricing authoritative. A preview is reversible client state. If additional persistent data or new architecture becomes necessary, capture the decision separately during implementation. Do not add a renderer, new simulation dependency or asset pack just to change frame styling.

**Future verification.** Exercise 1440 x 900, 1280 x 720, 768 x 1024, 390 x 844 and 844 x 390 with pointer, keyboard, touch, reduced motion, mute and all five locales. At 100%, 115% and 130% text, check long names, full bags, empty slots, wrong drops, interrupted saves, party placement, blocked sight, a defeated ally and results. Require readable labels at 4.5:1 and essential non-text boundaries at 3:1 after composition. Test two light scenes, dark water and a dense crowd. No input should reach the world through an open modal.

For a first usability pass, give five new players the same starting state and no verbal coaching. Target at least four who can identify remaining AP and the current actor within three seconds, equip from an open bag within ten seconds and explain what the first forge will cost. Log wrong activations, backtracking and time to recover. These targets await testing.

For the future code change run `just pr-ready`, `just check`, `just check-assets` and `just wasm-build`. Run `just verify-formal` for simulation or protocol changes. Preserve the 400 KiB optimized WASM ceiling checked by `tooling/xtask/src/main.rs` and five-locale parity. None of those build or runtime gates was run for this read-only study.

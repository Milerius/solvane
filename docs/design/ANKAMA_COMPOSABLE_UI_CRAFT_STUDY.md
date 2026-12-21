# Solvane | A workspace for equipment, characteristics and quests

**Worker 27-UI · 21 December 2026 · Design study and interactive proposals**

**Use Chronicle Dock for field play and Gilded Atelier for build planning.** Keep one inventory, one quest selection and one set of preview results behind both arrangements. The test is simple. Can Lyra inspect a cloak, see what the fifth set piece changes, and walk toward a quest without closing her work?

| Try at 1440 x 900 | Starting composition | Best first test |
|---|---|---|
| **Gilded Atelier (Selected Direction)** | Three independent windows plus a pinned comparison. The four rectangles occupy 842,028 px², or 65.0% of the stage. | Compare Wake Silk against Rune Pack. Open the eight sets, pick a piece, then move the journal by its title. |
| Chronicle Dock (Archived Alternative) | Two drawers occupy 429,968 px², or 33.2%. The clear middle between their inner edges measures 800 px, or 55.6% of the width. | Hover the same cloak. Watch the signed changes under the hero. Tear off the drawer, then return it to the edge. |

These budgets count panel bounds at first open. They exclude shadows, the compass, tracker, layout controls and bottom console. The dock deliberately trades some central space for a comparison during inspection. These are geometric calculations, not captured frames.

## Six findings that change the design

1. **Give movable panels a distinct contract.** Dofus has 695 visual-tree records. Thirty reference a magnetic drag container, 29 of those specify drag position and seven give explicit handle heights from 25 to 100 authored units. Another 180 records reference a general window component, with zero overlap in that scan. Wakfu ships individual 20 x 240 move and pin strips and a 20 x 20 resize corner. Solvane's C and I route to one ledger. Its toggle closes overlays before calling `showModal()`. Separate inspection from transactions. Keep the world targetable between panels. [D1, W1, S1]
2. **Reserve metal for edges and meaning.** Four Dofus UI records match 31/10/31/10 cuts. A dark-stone sample uses 27/27/24/23. Wakfu's small and medium header pairs grow from 360 x 48 to 720 x 56, twice the width with just 17% more height. Solvane already uses four corner gradients, inset rims and a 14 px blur. Give the corners a fixed silhouette, stretch the rail and keep a quiet center. [D2, W1, S2]
3. **Let the painted item do more work.** Dofus uses 7 x 4 and 7 x 10 item grids at the same 60-unit size, plus 18 distinct equipment IDs. Wakfu has 23 gear pictograms at 40 x 40 and nine 36 x 36 rarity frames. Solvane already lays out 12 positions in two columns, but the effective desktop rule puts 34 px art inside 76 x 61 cells. Its four-column gear tiles repeat names. Use quiet square wells with larger art, keep full names in inspection, and retain the companion reservation. [D1, W1, S2, S3]
4. **Separate preview, selection and commitment.** Eleven Dofus trees have a pin shortcut marker, seven have a pinned-close control and one has an item-compare shortcut. Wakfu's idle and hover tooltip backgrounds share a 308 x 202 footprint, with 11 separate 78 x 78 border resources. Solvane already has hover, focus, click-to-pin, double-click equip, conflict checks and a versioned preview. The current stats page hides both bag and comparison. Keep one stable card and let the same preview light the stat strip. [D1, W1, S3]
5. **Keep the cost visible while editing a build.** Dofus has separate main, secondary, advanced and detailed stat views, a 116-unit fixed allocation row and a minimized allocation tree with the title bar disabled. Wakfu has 46 characteristic pictograms, 45 at 22 x 22, one at 24 x 24. Solvane summarizes six values and exposes eight point choices with one +1 control per choice. Keep the four resource orbs, add Initiative beside Lock and Dodge, and separate allocation, sources and presets. [D1, W1, S3]
6. **Let the tracker and journal have different jobs.** Six Dofus quest trees separate the journal, row, objective and compact equivalents. The full view contains seven quest-category toggles, search, a step selector and a one-row reward grid with 62-unit cells. The compact tracker declares a 30-unit handle and all three resize flags. Wakfu has a 32 x 270 quest tile and group quest marks at 16 x 18 and 24 x 24. Solvane already has a two-column journal, four milestone checks, a focused quest, Follow and Walk There. Give the wide view a dossier and preserve up to three actionable pins when it closes. [D1, W1, S4]

## Evidence and limits

The question was which decisions need to stay on screen together. All reference access was local and read-only. Only aggregate structure, dimensions and derived contrast inform this work. No Ankama executable was launched. No media, font, localization, story, source, extracted bundle or client code entered the workspace. Neither browser tools nor client instrumentation were used.

### Local inspection receipt

Paths for D and W are relative to `~/Library/Application Support/Ankama/Games/`. Project paths for S are relative to `crates/client-web/static/`. The method distinguishes structural evidence from interaction hypotheses.

| Key | Locator and repeatable measurement | Result |
|---|---|---|
| R | `../rea` 7.1.0, source modules `src/domain/unityfsFormat.ts`, `zipEndOfCentralDirectory.ts`, `zip/zipCentralHeader.ts` and the binary reader. Node 26.13.1 and cached TypeScript 5.9.3 compiled these modules in memory. | REA read the three UnityFS headers and walked both ZIP central directories to their exact declared lengths. This was a source-module run. |
| D1 | Dofus release 3.8.4.9. Under `dofus/Dofus.app/Contents/Resources/Data/StreamingAssets/aa/StandaloneOSX/`, read the UI elements bundle header, block table, serialized object table and layout metadata. Python with local LZ4 decoded only blocks intersecting the first serialized file in memory. Count a marker at most once per tree. | UnityFS v8, 17,694,665 bytes, 624 blocks. The first file is 15,896,664 bytes. 695 visual-tree records have 694 distinct names. There are also 1,183 style records. Counts here use records, avoiding accidental merging by name. |
| D2 | Same folder, TSS and dark-stone bundles, 2,130,060 and 2,339,087 bytes. Check normalized RGBA component tuples in the standard theme and packed border tuples in the serialized regions. Cross-check field meanings against [the previous study, section 4](ANKAMA_UI_UX_BENCHMARK_STUDY.md). | The three REA sizes matched disk. The 95 x 32 border example has a 33 x 12 stretch center. The 64 x 64 asymmetric example leaves 13 x 14. Order is left, bottom, right, top. |
| W1 | `wakfu/contents/gui_jar/gui.jar` and `wakfu/contents/data/data.jar`. Inspect member families and read the 18-byte TGA headers for size. Inspect the provided Nightflow theme XML and color definitions under `wakfu/themes/`. | 22,940 GUI entries over 1,721,314 directory bytes. Eight data entries over 467 directory bytes. Five header images, three window resources, three tooltip backings. 208 color entries, 207 IDs. Nightflow declares theme version 2.0 and target 1.90 in the previous study. Installed resources alone do not identify the active skin or a running 2.1 build. |
| S1 | `js/templates/ledgers.js`, `js/ui/windows.js` and `js/ui/hud.js`, especially the world toggle and overlay cleanup. | Seven ledger dialogs in the ledger template. Overlay teardown closes the map, clears three preview owners and closes all open members. World focus, combat keys and world sites also consult open dialogs. |
| S2 | `css/modals.css` and later `css/capstone.css` rules at widths of at least 1100 px. | At 1440, the effective character cap is 1220 px, 84.7% of the viewport, with 36% / flexible / 25% columns. The earlier rule caps at 1060. The quest cap is 790, with a 1.15 to 1 split. |
| S3 | `js/ui/inventory.js`, `paperdoll.js`, `sets.js`, `items.js` and `character.js`. [ADR-0027](../adr/ADR-0027-full-paperdoll-rarities-relics-and-regional-panoplies.md) supplies the slot and set vocabulary. | Three inventory categories, a compatibility filter, separate gear and model indices, seven grade tokens, two chase limits, one preview owner, one-point allocation call. |
| S4 | `js/ui/dialogue.js` and `navigation.js`, including story entry, chapter rendering, destination resolution and navigation revision checks. | One tracked ID, one focused objective, an expandable secondary list, and a travel action that closes the journal before resolving a route. |

**Resize evidence within the 30 magnetic trees**

| Attribute | Explicit yes | Explicit no | Absent |
|---|---:|---:|---:|
| Horizontal | 3 | 21 | 6 |
| Vertical | 5 | 19 | 6 |
| Corner | 4 | 22 | 4 |

An absent field carries no inferred default. Dofus's full journal and item list use the general window family. The compact quest tracker carries the magnetic role. Wakfu's image headers identify possible affordances. Neither source proves a particular three-window combination, drag threshold, focus ordering, shade gesture, docking algorithm, saved position format, layout editor or reset command. All such behaviors below are Solvane decisions. No claim is made that either native client uses browser storage.

### Light, contrast and depth

Linearize normalized sRGB channels with the 0.04045 breakpoint. Compute Y as 0.2126 R + 0.7152 G + 0.0722 B. Divide the brighter Y plus 0.05 by the darker Y plus 0.05. These values compare declared solid colors. They do not measure rendered text or an animated background.

| Source | Base Y | Neighbor / base | Emphasis / base | Reading |
|---|---:|---:|---:|---|
| Dofus standard theme [D2] | 0.01342 | 1.64:1 | 15.08:1 primary, 8.34:1 secondary | Lighter structure can survive beside a deep well. |
| Wakfu Nightflow [W1] | 0.01434 | 1.09:1 | 12.72:1 objective, 16.32:1 white | Keep rows close in tone. Signal selection with a shape as well as color. |
| Atelier ink on `#0e222c` | 0.01419 | 9.95:1 secondary text | 14.11:1 ivory, 11.23:1 gold | Leave the strongest accent for an action or a total. |
| Dock ink on `#191f29` | 0.01347 | 10.07:1 secondary text | 14.27:1 ivory, 12.26:1 mint | A cool selection survives warm terrain. |
| Codex paper `#ebd5a5` | 0.67967 | 6.66:1 brown | 9.73:1 dark ink | Fade scenery under the reading area. |

Nightflow's tooltip backing is 94.9% opaque. Use a solid underlay behind numbers regardless of scene. Keep translucent glass to the tracker and location plate. Production checks should sample the final composite against pale sky, blossom, dark water and high-contrast paving. Target 4.5:1 for normal text and 3:1 for meaningful outlines. Signed values, checks, lock silhouettes and striped resistance bars must survive removal of hue.

## Solvane implementation specification

### Geometry at 1440 x 900

Coordinates are CSS pixels from the top left. The prototypes uniformly scale the stage on smaller displays. The production adaptation below uses reflow.

| Region | Gilded Atelier x, y, w, h | Chronicle Dock x, y, w, h |
|---|---|---|
| Quest tracker | 18, 15, 356, content | 12, 11, 308, content |
| Characteristics | 18, 122, 356, 654 | Secondary tab of the right drawer |
| Adventure Codex | 390, 376, 580, 400 | 12, 78, 308, 698 |
| Equipment and inventory | 986, 75, 436, 701 | 1120, 78, 308, 698 |
| Item comparison | 718, 76, 252, 284 | 852, 372, 252, 284 on inspection |
| Command console | 118, 796, 1204, 104 | 160, 796, 1120, 104 |

Atelier reserves 16 px gutters between the dashboard, journal, comparison and equipment. Its first comparison sits directly above the journal. Dock leaves the bridge clear between x 320 and 1120. A focusable control on each drawer changes between detached and edge-bound placement. Explore stows the drawers. Craft & Gear restores the split. Raid HUD reduces the tracker and shows party health. In both directions keep the four spell centers, consumables, portrait, gauges and C / I / K / J / M / B / U / Esc commands in a stable bottom band as windows move.

### DOM, focus and movement

Mount one workspace root adjacent to the existing world canvas. Keep the existing session and event bus. Here is the proposed production structure.

~~~html
<div id="workspace">
  <aside id="quest-tracker" aria-label="Tracked quests"></aside>
  <section id="attributes" aria-labelledby="attributes-title" hidden>
    <header data-drag-handle>
      <h2 id="attributes-title" tabindex="-1">Characteristics</h2>
      <button aria-pressed="false">Pin</button>
      <button aria-expanded="true" aria-controls="attributes-body">Collapse</button>
      <button>Close</button>
    </header>
    <div id="attributes-body"></div>
  </section>
  <section id="atelier" aria-label="Equipment" hidden></section>
  <section id="codex" aria-label="Adventure Codex" hidden></section>
  <aside id="comparison" aria-label="Item comparison" hidden></aside>
  <div id="snap-guides" aria-hidden="true" hidden></div>
  <div role="status" aria-live="polite"></div>
</div>
~~~

1. Extract the read-only panes from the ledger templates. Give each a stable ID and controller, with open, close, raise, shade, pin and dock actions. Toggle the requested pane independently. C and I have separate identities in Atelier. Dock changes the active tab and a second press stows that drawer. K and B can register the same lightweight shell. Keep actual confirmations, NPC choices, upgrade, retreat and destructive actions modal.
2. Replace broad `dialog[open]` tests for these panes with an explicit blocking-overlay test in world focus, site activation, pointer and key routing. Preserve combat, fitting, offline, IME, input, pending action and adventure guards. Keep result dismissal ahead of workspace shortcuts. Escape dismisses transient inspection first, then the uppermost unpinned panel, then the menu. Restore focus to the invoker or canvas. A pointer on free terrain reaches the world once.
3. Put `pointer-events:none` on the workspace and guides, `auto` on actual surfaces. Raise on pointer down or focus entry. Maintain a small ordered list and renumber on each raise. Keep guides noninteractive above the stack, with blocking native dialogs above everything. A pinned window resists ordinary movement. Edit Layout allows repositioning. A pinned quest is a separate navigation preference.
4. Start a move only on the handle outside interactive descendants. Capture the primary pointer. After 4 CSS px of movement, divide client deltas by stage scale, clamp to a reachable viewport and preview edge alignment inside 20 px. Use a 12 px edge inset and a 24 px edit grid. Release or cancel always clears capture state. In production include keyboard moves by grid step and a visible docking command for users who cannot drag.
5. The samples save coordinates, anchor, pin and shade in separate versioned localStorage records for each direction. Ignore invalid coordinates, clamp on restore and catch storage failures. Reset restores the authored placements. For shipping, key by layout version, local character and breakpoint, persist on release, store normalized free coordinates plus edge offsets and restore on resize. Keep inventory, points and quest completion out of this record.
6. On combat entry suspend field panels, cancel preview ownership and restore only eligible panes after the result is dismissed. No networking operation may hold a close button hostage. Use separate error boundaries for inspection rendering and frame updates. On logout clear transient identity, pending comparisons, destinations and focus state.

### Material construction

~~~css
#workspace { position: fixed; inset: 0; pointer-events: none; isolation: isolate; }
#workspace > :is(section, aside) { position: absolute; pointer-events: auto; }
#workspace [data-drag-handle] { touch-action: none; cursor: grab; user-select: none; }
#workspace [hidden] { display: none !important; }
#workspace .frame {
  border: 2px solid transparent;
  background: linear-gradient(#0e222c, #06131c) padding-box,
              linear-gradient(122deg, #86532b, #ffe4a0, #905a29, #ffedba) border-box;
  box-shadow: inset 0 0 0 2px #07141c, inset 0 0 0 3px #be904867,
              0 2px #3f2915, 0 9px 18px #04101a88;
}
#workspace .socket-field {
  display: grid;
  grid-template: repeat(6, var(--cell)) / repeat(2, var(--cell));
  grid-auto-flow: column;
  place-content: space-between;
}
~~~

Treat the frame like nine regions. Preserve four fixed corner boxes, stretch four independent rails and fill the center with a separate backing. The mockups use hand-drawn mirrored SVG lower spandrels, a central crest, metal gradients and recessed wells. Atelier pairs 45 px corners with a 45 px title band. Dock reduces corners to 30 px, rails to one pixel and headers to 42 px. Use system serif for names and system sans for actions and tabular digits. Keep a static focus outline and respect reduced motion. A rarity glint belongs on the small jewel only.

### Gear and inventory

- Keep the socket IDs in `paperdoll.js` independent from visible model indices. Left column, top to bottom, is Head, Amulet, Breastplate, Belt, Boots, Charm. Right is Cloak, Main Hand, Offhand, Ring I, Ring II, Companion. Preserve the reserved companion and show an explicit 2H padlock with the reason. Never count an offhand returned to the bag. Show Relic and Epic budgets separately.
- A uses 43 px sockets and eight bag columns. B uses 36 px sockets and six columns. Both expose three rows before scrolling. The glass-free wells sample a single cell per item. Use `background-size` of columns times 100% by rows times 100% and position each axis at 100% times index divided by count minus one. The base atlas is 4 x 4, equipment extension 4 x 8, monster sheet 4 x 6, spells 4 x 6. The 44 gear definitions use 32 extension cells and 12 base cells.
- All, Gear, Consumables, Materials and Quest share one filter state with query, grade, sort and optional socket. A second press on a grade clears it. Shift-click a worn slot or select an empty one to filter. Preserve grid arrows, Home, End and click selection. A double-click or compatible drop goes through the same equip path. Touch uses selection and the explicit Equip button.
- Hover or focus previews, click holds the selection, and close clears it. Compare identity and level first, replacement second, gains and losses third. Include removed items, lost thresholds and reasons for rejection. The eight-set selector opens the member checklist. Distinguish worn, prospective and absent members. Vanguard has six choices but a five-piece wearable ceiling. A two-handed hammer and offhand buckler are alternatives.
- Reuse the versioned preview in `paperdoll.js`. Key requests by character, version, catalog revision, socket and candidate. Ignore stale responses after a hover change, dismissal or reconnect. Use the same response for both card and strip. Keep the observed roster until the writer confirms. Disable mutations while walking where the existing controller requires it. Pods and example item counts are presentation fixtures.

### Characteristics and journal

**Characteristics.** Show HP, AP, MP and LP as numerals inside distinct orbs. Follow with Initiative, Lock and Dodge. Pair Solar, Tide, Gale and Root emblems with solid mastery bars and hatched resistance bars. The samples use illustrative scales of 150 and 60, respectively. Always print the actual number. Production scale labels must describe the range, with a marker for values beyond the display range. Keep points visible while changing the chosen attribute. Each preview computes Base including assigned points + Gear + Set + Charm = Total. For production show an unavailable contribution as unknown whenever the response cannot justify the split. Retain all eight supported allocation kinds, including Power.

The sample edits seven displayed attributes and offers +1, +5, +10 and Max. Presets update a local draft. Reset previews returning the draft points, and Save build lasts for this page session. The current character writer sends one point. Avoid replaying many single-point writes to imitate an atomic batch. Shipping bulk allocation, a server reset or persistent presets requires a separately validated contract.

**Codex.** Use expandable chapter groups, a selected quest ID and a list of zero to three pinned IDs. Derive counters from completed IDs within each group. Use current milestone evidence for the timeline and writer receipts for final completion. Keep the bellkeeper portrait separate from the objective creature. Put the active seal, creature, Locate and Walk There together. Keep XP, Sunmarks and item wells visible below them. On compact widths use a chapter ring and expand the tree over the dossier, preserving the selection.

A production Locate resolves the next reachable stand through `nextSite` and `destination` and focuses a map marker without movement. Walk There and tracker activation reuse the existing navigation revision, identity, space, combat and availability checks before `walk_to_world`. Report a missing target locally. Neither path pays a reward or edits progress. On the fourth pin show the existing three and invite removal. Selecting one destination leaves the other pins intact.

### Delivery boundary and acceptance

**Added WASM payload for these proposals is 0 bytes by construction.** Both are documents outside the build. They use internal CSS, inline JavaScript, system fonts, original SVG and relative links to project-owned images. A production shell can use existing ES modules, CSS and DOM events with the same WASM exports. Static frontend bytes, decoded textures and composition work still have a cost. No WASM build or binary comparison was run.

The windmill and harbor are crops of `world_dawnbreak_v2_preview.png`. Lyra uses the equipment preview, the Elder uses the Dawnbreak cast sheet, and the bottom console uses the spell sheet. The prototypes use sample dialogue, quantities, paths, build values and a still hero. Walking moves the marker and figure on the illustrated background. Gear changes update sockets and totals. There is no live ECS, animated rig or server connection. For production, `items.js` currently leases one preview and copies the world canvas. Leave that preview inactive while inspecting over the field unless the existing render path can preserve the world. Offer an explicit turntable in the fitting view. Simultaneous independent 3D cameras are outside this zero-WASM estimate.

**Production acceptance checks**

- At 1440 x 900 open C, I and J in Atelier. Drag across a sibling, pin, shade, reload and reset. Verify accessible controls and an unobstructed command strip. In Dock check both anchors, detachment, Escape and all three presets.
- At smaller widths switch to a single drawer or stacked pages before shrinking text. Keep touch alternatives for hover and drag. Check EN, FR, ES, PT and JA line lengths, keyboard traversal, contrast and reduced motion.
- Equip and undo a two-hander. Verify the offhand return, two ring destinations, distinct chase limits, membership thresholds and delayed preview rejection. Reconcile against a fresh server response before showing confirmed totals.
- Pin three objectives, reject the fourth, locate without walking, then walk. Switch zones while a request is pending. Disconnect during inspection and dismiss the final combat result offline.
- Validate any new JSON reads against the project's schema tests before implementation. This proposal introduces no live API fields. The static and DOM checks below are separate from GPU visual review.


## Verification receipt

On 21 December 2026 a read-only `python3 -B` script checked the three paths, document links, Unicode exclusions and all relative images. It parsed script boundaries with HTMLParser, checked PNG dimensions and WebP signatures, and ran `node --check -` on each complete inline program. Local parse5 and CSS Tree validated the documents and stylesheets. A Node DOM harness used jsdom with no browser process or resource loading. The harness supplied pointer capture and box dimensions from the declared CSS because jsdom does not lay out pixels. The following run exited 0.

~~~text
ANKAMA_COMPOSABLE_UI_CRAFT_STUDY.md OK, links resolve, forbidden dashes 0
proposal_1_gilded_atelier.html OK, forbidden dashes 0, images 7/7, inline script 1/1, node --check OK
proposal_2_chronicle_dock.html OK, forbidden dashes 0, images 7/7, inline script 1/1, node --check OK
docs/design tree forbidden dashes 0
docs/design/ui_proposals/proposal_1_gilded_atelier.html HTML5, CSS, DOM initialization, gear, sets, stats, quests, panel and keyboard controls OK
docs/design/ui_proposals/proposal_2_chronicle_dock.html HTML5, CSS, DOM initialization, gear, sets, stats, quests, panel and keyboard controls OK
~~~

Cases included malformed stored layout recovery, C / I / J and input focus, a snapped drag and saved position, reset, quest pin overflow and removal, map and walk, all eight set views, a conflicting Relic, two-handed equip, a compatible drop, stat preview and preset reset. Dock also exercised tear-off, reattachment and all three workspace presets. Browser rendering, real pointer hit-testing, clipping, scrollbars and final composited contrast remain for the 1440 x 900 GPU pass.


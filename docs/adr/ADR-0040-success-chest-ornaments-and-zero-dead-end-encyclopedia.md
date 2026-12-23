# ADR-0040 - Success chest, nameplate ornaments and the zero-dead-end Encyclopedia

Accepted on 2026-12-23 for Wave 37 (T-041). Builds on the successes of Wave 28,
the paperdoll of [ADR-0027](ADR-0027-full-paperdoll-rarities-relics-and-regional-panoplies.md),
the hall of [ADR-0036](ADR-0036-grand-guild-hall.md) and the canon locked in
[Volume 06](../lore/06_SUCCESSES_PRESTIGE_AND_GAMIFICATION.md) (T-040).

```decision
status: accepted
```

## Context

Wave 28 shipped 23 Successes with a register behind `[U]`. A traveler had to
open it, find the paid row and claim it. Volume 06 then locked 90 Successes,
13 ladder rungs, 30 titles, 14 ornaments and five hats for Trivet, and
Volumes 01 to 05 locked the pages, notices, codices and dossiers a traveler
can find. None of that prose could enter the client. `crates/i18n` had 6,815
bytes left under its `u16` offsets and the WASM bundle had 1,335 bytes left
under 786,432.

The Encyclopedia had four tabs whose records named one another in plain text.
The browser guessed at bosses from a kind number, so Latchback had no badge.

## Decision

1. The server owns every score, unlock, page and boss flag. The browser draws.
2. All new prose lives in `data/lore/locales/{en,fr,es,pt,ja}.json`, embedded in
   the server and fetched on demand. The WASM bundle does not change by a byte.
3. The chest, the wardrobe, the ladder, the grimoire and the register read one
   client store, `ui/prestige.js`, so two panels cannot disagree.
4. A name of a record in the Encyclopedia is a button to that record.

## Ledger and ladder

The catalog in `server-db/src/prestige/catalog.rs` holds the 90 rows of Volume 06
in six categories, worth 2,650 points. XP is twice the points and Sunmarks equal
them. The first 23 receipts already had those terms and keep their IDs.
27 rows are live. The other 63 are listed with `live: false` and the browser
says they are farther along the road. They cannot be claimed.

A receipt is one row in `character_achievements`. Successes and rungs share
that table, so both pay through the same guard:

```sql
UPDATE character_achievements SET claimed=1
WHERE char_id=? AND achievement_id=? AND claimed=0
```

Only a changed row pays. Claim All repeats until nothing waits, because the
points of one claim can open a rung. Flags, XP, Sunmarks and rung unlocks
commit in one savepoint. The first achievements API stays and shares the same
receipts, so a row paid by one API is already paid for the other.

| Points | Rung pays |
|---:|---|
| 50 | Title Road Sleeper, 150 Sunmarks |
| 100 | Ornament The Second Leaf |
| 200 | Sun-Ink Apprentice Shawl, reserved |
| 350 | Hat Thimble |
| 500 | Aura Your Own Answer, reserved |
| 750 | Hat Acorn Cap |
| 1,000 | Title Known in Three Kitchens, Six-Seam skins reserved |
| 1,250 | Hat Cork |
| 1,500 | Aura A Boatful of Stars, reserved |
| 1,750 | Hat Teapot Lid |
| 2,000 | Hat The Captain's Second-Best Mustache |
| 2,250 | Loose-Day Coat, reserved |
| 2,500 | Title Off Duty, ornament The Cup Under the Table |

A reserved keepsake has no art yet. The rung is paid and the card says the
keepsake is set aside for the traveler.

`character_prestige` holds the worn ornament and hat. The worn title keeps its
exact text in `characters.active_title`, so the first title API still works.
`character_lore` holds the filed pages. Both tables are created on open and
cascade with their character. Older saves need no other migration.

## HTTP contract

| Route | Behavior |
|---|---|
| `GET /api/successes?character_id=N` | Points, 90 rows, unclaimed IDs, 13 rungs, cosmetics, worn IDs, found and reachable pages |
| `POST /api/successes/claim` | `{character_id,id}` or `{character_id,claim_all:true}`. The reply adds `newly_claimed`, `granted` and the new sheet |
| `POST /api/prestige/equip` | `{character_id,slot,id}`. Slot is `title`, `ornament` or `trivet_hat`. Only an explicit `null` clears a socket |
| `POST /api/lore/discover` | `{character_id,id}`. The room checks the live pose, the writer checks the evidence |
| `GET /api/lore/pack/{locale}` | The pack with its 16 reading sites. Cached with an ETag |

Refusals: `unknown_success` 400, `success_locked` 409, `unknown_cosmetic` 400,
`cosmetic_locked` 403, `unknown_lore` 400, `lore_too_far` 409, `lore_locked` 403,
`unknown_locale` 404. A repeated claim returns 200 with empty `newly_claimed`
and zero `granted`.

Volume 06 sketched `POST /api/achievements/claim-all`. The shipped route is
`POST /api/successes/claim` with `claim_all`, since one route now settles rows
and rungs alike.

## Localization

English is the base. A locale file is laid over it key by key, so a missing
key shows English and never a blank. French, Spanish, Portuguese and Japanese
carry all labels, headings, categories, Success names, titles, ornaments, hats
and places. A page without translated prose is listed in `untranslated` and the
reader marks it as English. Tests walk all five served packs for blanks,
forbidden dashes and mismatched `{placeholders}`.

## The docked chest

`#quick-claim-chest` sits on the console rim above the dock. A badge counts
what waits. The lid is drawn in SVG:

| State | Prop |
|---|---|
| Nothing waits | Lid down |
| Rewards wait, Trivet's card is not reachable yet | A brass tack |
| Rewards wait, Trivet has turned up | Trivet holds the lid, wearing the equipped hat |

Trivet counts as met once `dossier_trivet` is reachable, after Q0.4. Volume 06
places the change at Act II, when Trivet joins Socket 11. Socket 11 has carried
the mount since [ADR-0033](ADR-0033-rideable-mounts-and-server-authoritative-saddle.md),
so the hat is a prestige slot of its own and the evidence of the card stands in
for the companion socket.

The drawer lists each waiting row with its full payment, one Claim per row and
one Claim All. It is a panel and not a dialog, so walking goes on behind it.
Escape or the close button dismisses it, offline too. After a claim the focus
stays inside the drawer. One write runs at a time. A lost reply is followed by
a fresh read of the ledger and the wallet, so a payment that settled is shown
and a payment that did not is still waiting.

## Toast and quiet beats

A new receipt shows a toast for 5.5 s with a one-click Claim. A receipt that
was already waiting at login never celebrates again. Several at once share one
toast.

While `document.body.dataset.quietSceneHold` is set there is no toast, chime,
glow or quest line. The badge still counts, since the server has committed. The
hold ends once the hero has walked more than 3 m from where the scene stopped,
or changes zone. Combat, open dialogs, cinematics and result cards hold the
toast in the same way.

Volume 06 names nine quiet beats. One has shipped: Kip opens his glove at the
end of Q3.1. The other eight belong to later chapters. Those scenes raise the
hold by emitting `QuietScene` on the client bus. No further HUD work is needed.

## Ornaments, titles and hats

`ui/ornaments.js` draws the twelve canonical ornaments and the crests of Trivet
and Comfort Lisle. Each has a ribbon, a crest, a left wing, a right wing and a
pendant. The name sits in the ribbon as text. All motion is inside
`prefers-reduced-motion: no-preference`.

`[U]` has three pages. The register is unchanged apart from its score, which
counts the whole road once the ledger is known. The ladder page shows the 13
rungs and all 90 rows by category. The wardrobe previews every title, ornament
and hat, also locked ones, on the hero's own name. Only the server decides what
can be worn.

Worn pieces show on the Character Sheet and over the hero in the open world.
The world plate is hidden in combat, fitting, arrival, dialogs, maps and result
cards, by script and again by stylesheet. The combat plates of
[ADR-0037](ADR-0037-wakfu-fight-camera-and-dungeon-ux.md) are untouched.

The plate follows the hero by mirroring the exploration camera in
`ui/nameplate.js`. Exporting the projected head point would cost WASM bytes the
bundle does not have. The mirror can drift by a few pixels while the camera
eases. Peers do not see each other's ornaments yet. That needs a presence field
and therefore a new world protocol version.

## Encyclopedia

The bestiary carries `is_boss`, `lore_blurb` and `behavior_note` from the
server. The badge reads `is_boss` and no kind number. Latchback and the
Bell-Archon are bosses. Drop rates print as a percentage, or as the words "Rate
unavailable", so `undefined%` cannot appear.

`openEncyclopediaTarget(tab, id)` is the only way to follow a link. It opens
the Encyclopedia when it is closed, selects the tab, clears the search and any
filter that would hide the record, scrolls to the card, focuses it and pulses
it twice. A back button retraces the links. `test/prestige_live.mjs` starts a
throwaway server, opens every record of the served guide and follows each link
it finds. It fails on the first one without a card.

| From | To |
|---|---|
| Monster | Zone, family, dungeon room, spoils, panoplies made from its spoils, filed pages |
| Item | Drop zone, monsters, recipes that make or use it, panoply, replaced item, filed pages |
| Recipe | Ingredients, result, workshop on the chart, zone of its Seals |
| Zone and dungeon | Families, foes, rare pool, panoplies, pages kept there |
| Page | Its zone, its place on the chart, each record it names |

A page is matched to records by their exact English names. In a translated page
only names left in English match. Tagging the pages is the upgrade if this
matters.

The species lines, item labels and the seven district names come from Volumes 03
and 05. They replace descriptions that repeated the item's own name.

## Tab 5, Lore and Grimoire

Five shelves: West Wing cases, Chronicles, the Orders, the Notices drawer and
the cast. 42 pages can be filed. Four scrolls and two Witness Tomes assemble
from their leaves.

- Cases A to E hold leaves L01 to L15. A gilt rail has 15 hooks and a hook
  gives its letter only with its leaf. At 15 leaves the rail spells TURN THE
  PAGE OVER, which is also what the initials of the English titles spell, and
  the register can be turned over. Other languages spread their own phrase over
  the same hooks.
- Era Tomes I to IV and four expedition scrolls.
- Eight codices with Vow, Brag and Grudge. Chronoseer and Oathbroker are on
  leave.
- Nine notices by Pell and Merren.
- Dossiers of Trivet, with its expert opinions, and Comfort Lisle.

An unread page shows a hint of where to look. Its title and text do not appear
in cards, links or search results. The locale pack is public, so this protects
the reader's surprise and is not a secret.

18 leaves and notices wait for chapters which have not shipped. They show their
hint and cannot be filed.

## Reading in the world

`[R]` or the prompt reads at any of 16 sites. Eleven are in the Grand Guild
Hall: Cases A to E, the lectern, the Orders alcove, the expedition table, the
wax-sleeve case, the notices drawer and the kitchen hatch. The Map Table and
four field sites hold the rest. A leaf missed in the field waits in its
Library case on the same evidence. A test proves that each stand can be
reached on foot and that the 24 cells of the Map Table circuit are free.

Filing a page asks the room actor whether the live hero stands in reach, with
the grace that other story props get. The client sends only the page ID.

The kitchen hatch shows five rivalries between the Orders, beginning with the
eggs. A traveler hangs a peg on either side. Pegs are kept in `localStorage`,
pay nothing and are not a Success, as Volume 06 asks in section 1.2.

## Drops

Ten rows are appended to the drop table so that the species of Act I leave
the materials Volume 03 gives them. The Ring lesson leaves its keepsake on the
first win only. Room guests of the Belfry leave their material with the paid
chest from tier 1 up and never in the fight itself.

Encounters sign their drop terms when they start. A plan signed before this
release has 11 rates. It decodes with zeros for the new rows and pays exactly
what it promised. Any other length is rejected. Reloading a content archive
follows the same rule.

## Consequences

- WASM stays at 785,097 bytes and world protocol stays at 15.
- The published site grows by two stylesheets and nine scripts, each at most
  450 lines. The lore pack loads after the world.
- Later chapters add a Success by giving its row evidence. The receipt table
  and the client need no change.
- The formal replay builds the server in a scratch tree. It now links `data`,
  since the lore packs are embedded at compile time.
- `tests/prestige_chest.rs` models two Successes, one rung and one title in
  Stateright and replays every transition on SQLite. Removing the single
  payout, the point threshold or the paid check each gives a counterexample.

## Left out

- Mounted auras, stele cosmetics and wardrobe sets. Volume 06 clears no aura
  for release and their art does not exist. Their rungs reserve them.
- Hammer's Nightcap, the sixth hat. It comes with the second Crypt stele.
- Ornaments over other players and the crowd collapse that goes with them.
- Trivet asleep on the closed lid. It follows First Watch in Act V.

import { mastery, book, anatomy } from './spellbook.js?v=32';
const paths={
 helm:'M3 16v-5q0-9 9-9t9 9v5l-4 5-2-8 5-2-8 1-8-1 5 2-2 8ZM12 3v14',
 cloak:'M10 3 6 6 3 21l9-2 9 2-3-15-4-3-2 2ZM10 7l-2 9m6-9 2 9',
 buckler:'M3 4l9-2 9 2v8q0 5-9 10-9-5-9-10ZM12 6l4 4-4 5-4-5Z',
 amulet:'M3 3q2 10 9 10t9-10M12 12l4 5-4 5-4-5Z',
 plate:'M4 3l5-1q3 6 6 0l5 1 2 6-4 2-1 9-5 2-5-2-1-9-4-2ZM6 10l6 3 6-3M12 13v8',
 belt:'M2 7q10 3 20 0v9q-10 3-20 0ZM8 10h8v6H8Z',
 boots:'M4 2h10l-2 11 8 3 1 5H3l2-14ZM5 7h8m-9 9 8-3',
 ring:'M9 6l3-4 3 4-3 3ZM8 7a8 8 0 1 0 8 0M6 13q1 7 8 6',
 star:'M12 1 15 9 23 12 15 15 12 23 9 15 1 12 9 9Z M4 4l2 2m12 12 2 2M4 20l2-2M18 6l2-2',
 sun:'M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2M12 7l5 5-5 5-5-5Z',
 water:'M12 2Q9 8 5 12C-1 26 26 25 18 11ZM8 15q1 4 5 3',
 wind:'M2 12h13c9 0 6-10 2-7q-2 1-1 3M5 8h4q4-1 2-4T7 5M4 16h10q5 1 3 4t-4-1',
 leaf:'M4 19C1 1 15 9 21 3Q22 21 6 20L3 22M6 19 17 9M12 14v-3m0 3h4',
 stats:'M12 2 21 6 19 17 12 22 5 17 3 6Z M8 15v-4m4 6V7m4 8V9',
 bag:'M7 6q0-5 5-4t5 4M5 6q-3 3-2 12t18 0q1-9-2-12Z M4 9l8 5 8-5M10 12l2-2 2 2-2 4ZM7 14v5h10v-5',
 book:'M2 4q6-2 10 2 5-4 10-2v15q-6-2-10 2-5-4-10-2ZM12 6v15M5 8l4 1m-4 3 4 1M15 9l4-1m-4 5 4-1',
 pin:'M8 3h12l-2 3-1 6 3 4H4l3-4 2-6ZM12 16v6M9 6h9',
 close:'M6 6l12 12M6 18 18 6',minus:'M5 12h14',plus:'M5 12h14M12 5v14',
 locate:'M12 22C-9-3 33-3 12 22ZM12 7a3 3 0 1 0 .1 0',
 walk:'M4 6l6 6-6 6m8-12 6 6-6 6',down:'M5 9l7 7 7-7',
 grid:'M3 3h7v7H3Zm11 0h7v7h-7ZM3 14h7v7H3Zm11 0h7v7h-7Z',
 reset:'M4 11a8 8 0 1 1 2 7M3 4v8h8',
 search:'M17 17l5 5M10 3a7 7 0 1 0 .1 0',
 sword:'M4 20 19 5l3-2-1 5L8 18M4 12l8 8M3 17l4 4',
 potion:'M9 2h6v3H9Zm1 3v4C-8 26 32 26 14 9V5M5 15q3-3 7 0t7 0',
 gem:'M2 8l5-5h10l5 5-10 13ZM2 8h20M8 8l4 13 4-13-4-5Z',
 lock:'M5 10h14v11H5ZM8 10V7a4 4 0 0 1 8 0v3M12 14v3',
 moth:'M12 10C-4-8 2 17 8 14Q3 25 12 17 21 25 16 14C22 17 28-8 12 10Zm0 0v7m0-7L9 4m3 6 3-6',
 dock:'M3 4h18v16H3ZM15 4v16M11 12H5m3-3-3 3 3 3',
 float:'M13 3h8v8m0-8-10 10M10 6H3v15h15v-7',
 map:'M2 6l7-3 6 3 7-3v15l-7 3-6-3-7 3ZM9 3v15m6-12v15',
 spell:'M12 2v20M3 6l18 12M3 18 21 6M12 6l6 3v6l-6 3-6-3V9ZM9 2l3 3 3-3M9 22l3-3 3 3',
 paw:'M6 16q6-10 12 0t-6 4Q2 24 6 16ZM3 7q-3 6 2 5t-2-5M8 3q-2 6 2 5t-2-5M16 3q2 6-2 5t2-5M21 7q3 6-2 5t2-5',
 sun_strider:'M5 13q3-4 8-3l3-6 2-1 3 2-3 1-1 7q-1 4-5 4l1 5h-2l-2-5H8l-2 5H4l2-6q-3 0-5 2 0-3 4-5ZM17 4l-2-3 1 0 2 2 2-2 0 1-1 2Z',
 reef_skimmer:'M2 10q3 1 6 2 4-3 7-1l2-4 3-1 2 3-3 1q0 5-3 6l1 4h-2l-2-4H9l-2 4H5l1-5q-2-2-4-6ZM9 10q2-6 8-7-4 3-4 7Z',
 sky_drake:'M2 19q4-1 5-4-3 0-6 2Q2 7 10 2q-1 5 1 8l4 1 3-5 4-1 1 3-4 2q0 5-4 6l1 4h-2l-3-4-2 4H6l1-4q-2 2-5 1ZM12 9q2-5 7-7-4 4-4 8Z',
 trophy:'M6 3h12q0 12-6 12T6 3ZM6 5H2q0 7 6 6m10-6h4q0 7-6 6M12 15v5m-5 1h10M10 8l2-2 2 2-2 2Z',
 gear:'M9 2h6l1 3 3 1 3 5-2 2v4l-4 3-4-1-3 2-5-3v-4l-2-3 3-5 3-1ZM12 8a4 4 0 1 0 .1 0',
 chat:'M3 4h18v13H10l-6 5v-5H3ZM7 9h10M7 13h7',
 check:'M4 12l5 5L20 6',
 scales:'M2 7h20M12 3v17M7 21h10M6 7l-4 8q4 4 8 0ZM18 7l-4 8q4 4 8 0Z'
};
const symbols=`<svg width="0" height="0" style="position:absolute;width:0;height:0" aria-hidden="true">
<defs>
<linearGradient id="atelier-brass" x2="1" y2="1"><stop stop-color="#ffe4a3"/><stop offset=".37" stop-color="#9f6326"/><stop offset=".56" stop-color="#ffe3a2"/><stop offset="1" stop-color="#936135"/></linearGradient>
<symbol id="atelier-corner" viewBox="0 0 48 48">
<path fill="url(#atelier-brass)" d="M1 0Q3 20 9 23L13 28 24 28Q29 36 48 47H9L1 39ZM6 16L4 7Q11 19 20 18Q16 25 6 16ZM30 37Q36 39 40 36L48 39Q39 41 30 37Z"/>
<path stroke="#51331b" d="M5 22Q14 39 34 44M19 32 25 34 29 40Z"/>
<path fill="#102c34" d="m11 30 8 8-8 7-7-7Z"/><path fill="#76e1cc" d="m11 33 4 5-4 4-4-4Z"/>
</symbol>
${Object.entries(paths).map(([name,d])=>`<symbol id="atelier-${name}" viewBox="0 0 24 24"><path d="${d}"/></symbol>`).join('')}
</defs>
</svg>
`;

const icon=name=>`<svg aria-hidden="true"><use href="#atelier-${name}"/></svg>`;
const control=(key,label,name,attrs='')=>`<button class="icon" id="${key}" title="${label}" aria-label="${label}" ${attrs}>${icon(name)}</button>`;
const edges=['',' right'].map(c=>`<svg class="edge${c}" viewBox="0 0 48 48" aria-hidden="true"><use href="#atelier-corner"/></svg>`).join('');
function panel(id,key,name,letter,body,caption) {
  return `<dialog class="atelier-panel" id="${id}" aria-modal="false" aria-labelledby="${id}-title" aria-keyshortcuts="${letter}">
    <div class="handle" id="${id}-handle" tabindex="0" role="group" aria-label="Move ${name} with arrow keys">
     <span class="badge">${icon(key)}</span><h2 id="${id}-title" data-caption="${caption ?? ({stats:'sheet',book:'codex',bag:'bag'})[key]}">${name}</h2>
     <svg class="flourish" viewBox="0 0 82 22" aria-hidden="true"><path d="M1 11h30q8 0 8-7Q27 8 41 16Q55 8 43 4q0 7 8 7h30M18 7l5 4-5 4-5-4Zm46 0-5 4 5 4 5-4Z"/></svg>
     ${control(id+'-pin','Pin position and keep above windows','pin','aria-pressed="false"')}
     ${control(id+'-shade','Collapse window','minus','aria-expanded="true"')}
     ${control(id+'-close','Close window','close')}
    </div>
    ${body}${edges}
   </dialog>`;
}

const stats=`<div class="sheet">
 <div class="vitals" id="stat-vitals"></div>
 <div class="secondary well" id="summary"></div>
 <div class="elementTable" id="masteries"></div>
 <div class="tabs" id="stat-tabs" role="group" aria-label="Build">
  <button data-caption="allocation">Allocation</button><button data-caption="sources">Sources</button><button data-caption="presets">Presets</button>
 </div>
 <div id="stat-body">
  <div class="alloc" id="allocation">
   <div class="row points"><strong id="remaining"></strong><b class="fill" id="point-banner"></b>${icon('star')}</div>
   <select id="attribute" aria-label="Attribute"></select>
   <div class="parts" id="stat-parts"></div>
   <div class="amounts row" id="character-stats"></div>
   <div class="line" id="allocation-hint"></div>
  </div>
  <div id="sources" hidden></div>
  <div class="presets" id="presets" hidden></div>
  <div class="notice" role="status" id="stat-note"></div>
 </div>
 <div class="gauge experience" id="sheet-xp"><i></i><span data-key="hud_xp"></span><b></b></div>
</div>`;
const codex=`<div class="book" id="journal">
 <button id="chapter-toggle" aria-expanded="false" aria-controls="quest-groups">Chapters</button>
 <div class="chapters" id="quest-groups">
  <div class="line overline"><span data-caption="chapters">Chapters</span> <b id="journal-count"></b></div>
  <div id="quest-list"></div>
  <details id="field-notes"><summary><span data-caption="notes">Field notes</span> <small id="field-count"></small></summary><div id="milestones"></div><div id="chronicle-totals"></div></details>
 </div>
 <article class="folio" id="chapter"></article>
</div>`;
const inventory=`<div id="paperdoll">
 <div id="sheet-plate" hidden></div>
 <div class="line identity">
  <span class="order-seal" id="sheet-crest"></span>
  <div class="fill"><strong id="sheet-name"></strong><small id="sheet-title" hidden></small><small id="sheet-order"></small><small id="gear-delta" hidden></small></div>
  <div id="chase-limits"></div>
 </div>
 <div id="showcase">
  <div class="platform"></div>
  <canvas id="item-view" width="448" height="448" tabindex="0" hidden></canvas>
  <div id="gear-slots"></div>
  <button id="customize-look" data-key="hud_customize_look"></button>
 </div>
 <div id="bag">
  <nav class="tabs" id="bag-tabs" aria-label="Bag">
   <button data-caption="all">All</button><button data-caption="bagGear">Gear</button><button data-caption="supplies">Consumables</button><button data-caption="materials">Materials</button><button data-caption="quest">Quest</button>
  </nav>
  <div class="row filters">
   <label class="search fill">${icon('search')}<input type="search" id="bag-search" placeholder="Search bag" aria-label="Search bag" maxlength="80"></label>
   <div class="row" id="rarity-filter" role="group" aria-label="Rarity"></div>
   ${control('clear-filters','Clear bag filters','reset')}
  </div>
  <button id="slot-filter" hidden></button>
  <div class="bag" id="bag-grid">
   <div id="gear-grid"></div><div id="satchel"></div>
   <div id="bag-empty" hidden></div>
  </div>
  <div class="line wallet purse"><div id="inv-wallet"></div><span id="pods"></span>
   <button id="collection-toggle" data-caption="collections" aria-expanded="false" aria-controls="collections">Collections</button>
   <button id="stables-toggle" data-key="stables_title" aria-expanded="false" aria-controls="stables"></button>
  </div>
 </div>
 <div id="collections" hidden>
  <div class="line"><h3 data-caption="collections">Collections</h3>${control('collection-close','Return to bag','close')}</div>
  <details id="panoply-list" open><summary data-caption="panoplies">Panoplies</summary><div id="panoply-tiers"></div></details>
  <details><summary data-key="hud_charms"></summary><div class="charm-list" id="sheet-charms"></div><div id="inv-charms"></div></details>
  <details id="professions"><summary id="jobs-heading"></summary><div id="sheet-jobs" class="jobs" aria-live="polite"></div></details>
 </div>
 <section id="stables" aria-labelledby="stables-heading" hidden>
  <div class="line"><h3 id="stables-heading" data-key="stables_title"></h3>${control('stables-close','Close stables','close','data-label="close"')}</div>
  <p data-key="stables_hint"></p>
  <div id="stable-list"></div>
 </section>
 <div class="notice" role="status" id="equip-note"></div>
</div>`;
export default `${symbols}
<div id="atelier">
 <nav class="bezel row" id="layout-tools" aria-label="Workspace">
  ${control('layout-stats','Characteristics [C]','stats','aria-controls="characteristics"')}
  ${control('layout-journal','Adventure Codex [J]','book','aria-controls="quests-modal"')}
  ${control('layout-bag','Equipment and Bag [I]','bag','aria-controls="char-modal"')}
  <button id="layout-edit" aria-pressed="false" title="Edit HUD Layout" aria-label="Edit HUD Layout">${icon('grid')}<span>Edit HUD Layout</span></button>
  <button id="layout-reset" title="Reset Layout" aria-label="Reset Layout">${icon('reset')}<span data-caption="resetLayout">Reset Layout</span></button>
 </nav>
 <aside id="quest-tracker" class="atelier-panel" aria-label="Quest tracker">
  <div class="handle" id="quest-tracker-handle" tabindex="0" role="group" aria-label="Move quest tracker with arrow keys">
   ${icon('pin')}<span class="fill" data-caption="tracker">Quest Tracker</span><small id="quest-count"></small><small id="story-code" hidden></small>
   ${control('quest-toggle','Collapse tracker','minus','aria-controls="objectives" aria-expanded="true"')}
  </div>
  <div id="objectives"></div>
  <p id="navigation-note" role="status" hidden></p>
 </aside>
 ${panel('characteristics','stats','Characteristics','C',stats)}
 ${panel('quests-modal','book','Adventure Codex','J',codex)}
 ${panel('char-modal','bag','Equipment &amp; Bag','I',inventory)}
 ${panel('book-mastery','stats','Order Mastery','K',mastery,'orderMastery')}
 ${panel('spells-modal','book','Spellbook','K',book,'spellbook')}
 ${panel('spell-anatomy','sword','Spell Anatomy','K',anatomy,'spellAnatomy')}
 <aside id="comparison" class="bezel" aria-label="Item comparison" hidden>
  ${control('clear-pin','Close comparison','close')}
  <div id="compare-body"></div>
  <div id="set-picker"></div>
  <div class="row compareActions" id="pin-actions"><button id="compare-sets">Panoplies</button><button class="primary fill" id="apply-item"></button></div>
 </aside>
 <div id="layout-guide" hidden></div>
 <div id="atelier-toast" role="status" hidden></div>
</div>
<div id="harvest-counts" hidden><span id="herbs">0</span><span id="pearls">0</span><span id="shards">0</span></div>
`;

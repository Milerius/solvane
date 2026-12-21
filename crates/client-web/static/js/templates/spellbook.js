export const mastery=`
<div class="book-body mastery">
 <button id="return-mastery" class="return-book">Back to Spellbook</button>
 <div id="order-crown">
  <svg viewBox="0 0 310 109" aria-hidden="true">
   <g id="book-wing">
    <path d="M104 52C73 58 47 28 17 26Q40 35 40 46L9 40Q26 57 59 58L39 66Q69 78 110 67L91 82Q113 78 124 90" fill="#edbc6e" fill-opacity=".29"/>
    <path d="M1 54H110M47 48Q94 47 111 71M53 62Q97 55 95 73M54 26Q68 23 77 36L64 32ZM83 14l3 7 6 3-6 2-3 8-2-8-7-2 7-3ZM18 54l5-5 5 5-5 5zM74 88l4-4 4 4-4 4z"/>
   </g>
   <use href="#book-wing" transform="translate(310 0) scale(-1 1)"/>
  </svg>
  <span class="order-seal" id="book-crest"></span>
 </div>
 <strong id="book-order"></strong>
 <b id="book-role"></b>
 <p id="book-lore"></p>
 <div class="overline book-rule">Role profile · out of five</div>
 <svg id="role-radar" viewBox="0 0 318 191" role="img"></svg>
 <div class="overline book-rule">Elemental combo matrix</div>
 <div id="combo-matrix"></div>
 <p id="matrix-tip"></p>
 <div id="order-routes"></div>
</div>`;

export const book=`
<div class="book-body spell-library">
 <div id="kit-head" class="line">
  <button id="open-profile" aria-controls="book-mastery">Mastery</button>
  <select id="book-compare" aria-label="Compare Orders"></select>
  <select id="book-level" aria-label="Preview level"></select>
  <button id="open-anatomy" aria-controls="spell-anatomy">Anatomy</button>
 </div>
 <div class="line">
  <b class="overline">Elemental Ways</b>
  <button id="show-kit" class="plain">All spells</button>
  <small id="learned-count"></small>
 </div>
 <nav id="way-tabs" aria-label="Elemental Ways"></nav>
 <div id="spell-cards" aria-label="Spells and Order passives"></div>
 <div class="line" id="book-build">
  <button id="deck-balanced">Balanced</button>
  <button id="deck-burst">Elemental Burst</button>
  <button id="deck-guardian">Guardian / Control</button>
  <button id="deck-undo">Undo</button>
 </div>
 <div id="deck-slots" role="group" aria-label="Active deck"></div>
 <div id="deck-note" role="status"></div>
</div>`;

export const anatomy=`
<div class="book-body anatomy">
 <button id="return-anatomy" class="return-book">Back to Spellbook</button>
 <div id="spell-heading" class="row">
  <div id="anatomy-icon" class="medallion" aria-hidden="true"></div>
  <div class="fill">
   <div class="overline" id="anatomy-type"></div>
   <h3 id="anatomy-name"></h3>
   <div id="anatomy-cost"></div>
   <small id="anatomy-limit"></small>
  </div>
 </div>
 <div id="anatomy-ops"></div>
 <div id="state-popup" hidden>
  <button id="state-close" aria-label="Close state description">×</button>
  <b id="state-name"></b>
  <p id="state-description"></p>
  <div id="state-links"></div>
 </div>
 <div id="aim-well" class="spell-well">
  <div id="range-grid" role="group" aria-label="Seven by seven aiming grid"></div>
  <div>
   <div class="overline">Range · LoS · Area</div>
   <div id="grid-facts"></div>
   <div class="row">
    <button id="far-edge" aria-pressed="false">Far edge</button>
    <button id="test-pillar" aria-pressed="false">Pillar</button>
   </div>
  </div>
 </div>
 <div class="spell-well" id="power-well">
  <div class="line">
   <b class="overline" id="mastery-label">Mastery</b>
   <label class="row"><input id="mastery-range" type="range" min="0" max="150" step="1" aria-labelledby="mastery-label">
   <output id="mastery-value" for="mastery-range"></output></label>
   <button id="mastery-reset">My stats</button>
  </div>
  <div id="power-inputs">
   <select id="aim-facing" aria-label="Facing">
    <option value="0">Front</option><option value="10">Flank +10%</option><option value="25">Backstab +25%</option>
   </select>
   <div id="mark-options"></div>
  </div>
  <div id="power-value" role="status"></div>
  <small id="power-hint"></small>
 </div>
 <div class="spell-well" id="cast-well">
  <canvas id="cast-stage" width="800" height="288" aria-label="Illustrative tactical cast"></canvas>
  <div class="line">
   <span class="overline" id="cast-status">Cast rehearsal</span>
   <div class="row"><button id="cast-pause">Pause</button><button id="cast-replay">↻ Replay</button></div>
  </div>
 </div>
</div>`;

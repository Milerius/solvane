export default String.raw`
<dialog class="ledger discovery" id="encyclopedia-modal" aria-labelledby="guide-title">
 <div class="panel-heading">
  <h2 id="guide-title">Encyclopedia</h2>
  <input id="guide-query" type="search" placeholder="Search the archives" aria-label="Search the encyclopedia">
  <button data-label="close">×</button>
 </div>
 <nav id="guide-tabs" class="folio-tabs" aria-label="Collections"></nav>
 <div id="guide-pages">
  <aside><div id="guide-filters"></div><canvas id="guide-view" width="512" height="512" hidden></canvas></aside>
  <div id="guide-results" class="folio-grid"></div>
 </div>
</dialog>
<dialog class="ledger discovery" id="achievements-modal" aria-labelledby="success-title">
 <div class="panel-heading">
  <h2 id="success-title">Successes</h2>
  <strong id="success-points"></strong>
  <button data-label="close">×</button>
 </div>
 <div id="title-list"></div>
 <nav id="success-tabs" class="folio-tabs" aria-label="Success categories"></nav>
 <div id="success-results" class="folio-grid"></div>
 <div id="success-toast" role="status" hidden></div>
</dialog>
<dialog class="ledger" id="dungeon-modal" aria-labelledby="gate-title">
 <div class="panel-heading">
  <div><small>ACT I · RESONANCE</small><h2 id="gate-title"></h2></div>
  <button data-label="close" autofocus>×</button>
 </div>
 <div id="gate-rooms"></div>
 <div class="row" id="gate-stock"></div>
 <section id="gate-tiers" aria-label="Resonance tiers"></section>
 <div id="gate-note" role="status"></div>
 <div id="gate-party" class="row">
  <label for="gate-host">Host ID</label>
  <input id="gate-host" inputmode="numeric" maxlength="20" autocomplete="off">
  <button id="gate-join">Join Belfry</button>
  <button id="gate-map" data-key="action_warp_waystone"></button>
 </div>
 <div id="gate-chest"></div>
</dialog>
<dialog class="ledger" id="workshop-modal" aria-labelledby="station-title">
 <div class="panel-heading">
  <div><small id="artisan-label"></small><h2 id="station-title"></h2></div>
  <button data-label="close" autofocus>×</button>
 </div>
 <div id="station-jobs" class="jobs"></div>
 <div id="craft-toast" role="status"></div>
 <div id="craft-stage"><canvas id="craft-view" width="512" height="512" hidden></canvas><span>Preview equipment</span></div>
 <section id="station-recipes"></section>
</dialog>
<dialog class="ledger" id="spells-modal" aria-labelledby="book-title">
 <div class="panel-heading">
  <h2 id="book-title" data-key="hud_spells"></h2>
  <button data-label="close" autofocus>×</button>
 </div>
 <div class="row identity">
  <span class="order-seal" id="book-crest"></span>
  <div><strong id="book-order"></strong><b id="book-role"></b><p id="book-lore"></p></div>
 </div>
 <nav id="way-tabs" aria-label="Elemental Ways"></nav>
 <div id="spell-cards"></div>
 <div id="deck-note" role="status"></div>
 <div id="deck-slots" role="group" aria-label="Active deck"></div>
</dialog>
`;

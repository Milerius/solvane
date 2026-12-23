export default String.raw`
<dialog class="ledger discovery" id="encyclopedia-modal" aria-labelledby="guide-title">
 <div class="panel-heading">
  <button id="guide-back" aria-label="Back to the previous record" hidden>‹</button>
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
 <div class="panel-heading gilt-heading">
  <h2 id="success-title"><svg aria-hidden="true"><use href="#trophy"/></svg> Gilded Successes</h2>
  <strong id="success-points"></strong>
  <button data-label="close" autofocus>×</button>
 </div>
 <nav id="success-pages" class="folio-tabs"></nav>
 <div class="success-spread" id="success-register">
  <aside class="success-profile">
   <div id="achievement-ring" role="progressbar" aria-label="Total Success Points">
<svg class="ring" viewBox="0 0 284 217" aria-hidden="true">
<defs>
<linearGradient id="success-metal" x1="0" x2=".85" y1="0" y2="1"><stop stop-color="#fff5c2"/><stop offset=".25" stop-color="#bf8741"/><stop offset=".51" stop-color="#ffecae"/><stop offset=".72" stop-color="#a6672a"/><stop offset="1" stop-color="#ffe4a0"/></linearGradient>
<radialGradient id="success-enamel"><stop stop-color="#235659"/><stop offset="1" stop-color="#081b25"/></radialGradient>
<g id="success-leaf" stroke="url(#success-metal)" fill="url(#success-metal)"><path d="M92 197Q20 169 26 78" fill="none" stroke-width="1.7"/><path d="M27 105Q13 84 26 64Q34 83 27 105M28 119Q12 112 6 90Q22 98 28 119M35 142Q13 134 8 113Q27 123 35 142M49 162Q24 159 14 140Q33 143 49 162M67 181Q40 181 28 164Q52 167 67 181M95 198Q62 202 49 187Q74 186 95 198M28 116Q28 93 41 83Q40 101 28 116M35 139Q31 114 41 108Q44 120 35 139M47 161Q37 143 46 132Q54 148 47 161"/></g>
</defs>
<use href="#success-leaf"/><use href="#success-leaf" transform="translate(284 0) scale(-1 1)"/>
<g transform="translate(142 109)">
<circle r="100" fill="#08171d" stroke="url(#success-metal)" stroke-width="2"/>
<circle r="94" fill="none" stroke="#dcbe76" stroke-dasharray="1 6.38" stroke-width="5"/>
<circle r="87" fill="none" stroke="#224149" stroke-width="7"/>
<circle id="success-arc" r="87" fill="none" stroke="#ffce6d" stroke-width="7" stroke-linecap="round" transform="rotate(-90)" pathLength="100" stroke-dasharray="0 100"/>
<circle r="79" fill="url(#success-enamel)" stroke="url(#success-metal)" stroke-width="1.7"/>
<path d="M0 -108L8 -99L0 -87L-8 -99Z M0 85L8 96L0 107L-8 96Z" fill="#97f1da" stroke="url(#success-metal)" stroke-width="3"/>
</g></svg>
    <div><svg aria-hidden="true"><use href="#trophy"/></svg>
     <b id="score-current"></b><small id="score-cap"></small><span id="score-percent"></span>
    </div>
   </div>
   <div class="title-chooser">
    <label for="title-choice">Equipped title</label>
    <select id="title-choice" disabled></select>
    <div id="title-list" class="sr"></div>
   </div>
   <h3>Categories</h3>
   <nav id="success-tabs" aria-label="Success categories"></nav>
  </aside>
  <section class="success-ledger" aria-label="Achievement rewards">
   <div class="success-tools">
    <nav id="success-states" aria-label="Filter by progress"></nav>
    <button id="claim-all" disabled>Claim All</button>
   </div>
   <div id="success-results" tabindex="0" aria-label="Achievements"></div>
   <div id="success-toast" role="status" hidden></div>
  </section>
 </div>
 <section id="success-ladder" tabindex="0" hidden></section>
 <section id="success-wardrobe" hidden></section>
</dialog>
<dialog class="ledger" id="lore-modal" aria-labelledby="lore-place">
 <div class="panel-heading">
  <h2 id="lore-place"></h2>
  <button data-label="close" autofocus>×</button>
 </div>
 <div id="lore-note" role="status"></div>
 <div id="lore-pages" tabindex="0"></div>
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
`;

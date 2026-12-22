export default String.raw`
<aside id="room-hud" hidden>
 <div class="row"><strong id="room-name"></strong><b id="seal-state"></b></div>
 <span id="room-hint" role="status"></span>
 <button id="room-action" class="primary" hidden></button>
 <div id="room-tonics" hidden></div>
 <details id="room-lore"><summary>Chamber inscription</summary><p id="room-inscription"></p>
  <button id="leave-run" aria-haspopup="dialog">Vote to abandon run</button></details>
</aside>
<dialog class="ledger" id="boss-loot" aria-labelledby="boss-title">
 <div class="panel-heading"><h2 id="boss-title"></h2><button data-label="close">×</button></div>
 <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
 <strong id="boss-rewards"></strong><div id="boss-items"></div>
 <button class="primary" id="boss-done">Continue exploring</button>
</dialog>
<div id="combat-hud">
 <section id="combat-bar">
  <div id="turn-banner">
   <b id="turn"><span id="actor"></span><small id="round"></small></b>
   <div id="preparation" hidden><time id="deployment-time"></time><strong data-key="combat_placement_title"></strong>
    <span id="prepare-count"></span><button id="auto-place" hidden></button><span id="prepare-hint"></span></div>
  </div>
  <div id="admission" hidden></div>
  <div id="boss-phase" role="status" hidden></div>
  <div id="tonic-bar" hidden></div>
  <div id="challenge" class="challenge" role="status" hidden></div>
 </section>
 <section id="timeline" aria-labelledby="timeline-title">
  <div id="timeline-tools"><strong id="timeline-title"></strong>
   <button id="follow-active" aria-pressed="true" aria-keyshortcuts="V"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/></svg></button>
   <button id="recenter" aria-keyshortcuts="Home"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="6"/><path d="M12 2v6m0 8v6M2 12h6m8 0h6"/></svg></button>
   <button id="timeline-fold" aria-expanded="true" aria-controls="initiative"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m7 5 7 7-7 7m7-14 0 14"/></svg></button></div>
  <ol id="initiative"></ol>
 </section>
 <aside id="fighter-card" class="fighter-card" aria-labelledby="fighter-name" hidden>
  <header><strong id="fighter-name"></strong><small id="fighter-level"></small><button id="fighter-close">×</button></header>
  <div id="fighter-life"></div><dl id="fighter-stats"></dl><dl id="fighter-elements"></dl><ul id="fighter-states"></ul>
 </aside>
<aside id="fight-bubble" hidden></aside>
<div id="cinematic" role="status" hidden></div>
<div id="patrol-tip" hidden></div>
<div id="nameplates" aria-hidden="true"></div>
<div id="previews" aria-hidden="true"></div>
<div id="combat-floaters" aria-hidden="true"></div>
<div id="combat-result" role="dialog" aria-modal="true" aria-labelledby="outcome" hidden>
 <div id="battle-result">
 <section id="result-card" class="plate">
  <svg class="crest"><use href="#sun"/></svg>
  <h2 id="outcome"></h2>
  <div id="result-challenge" class="challenge" hidden></div>
  <small id="result-time"></small>
  <b id="level-up" hidden></b>
  <div id="loot"><span id="xp"></span><span id="coins"></span><span id="seal"></span></div>
  <div id="result-xp" class="gauge"><i></i><span data-key="hud_xp"></span><b></b></div>
  <div id="relic-chest" hidden></div>
  <div id="drop-grid"><div id="drop-item" aria-live="polite" hidden></div></div>
  <details id="battle-summary"><summary></summary><dl></dl></details>
  <aside id="level-toast" role="status" hidden>
   <strong id="level-title"></strong><span id="level-gains"></span>
   <button id="open-stats" class="primary" aria-keyshortcuts="C"></button>
  </aside>
  <button id="continue"></button>
 </section>
 </div>
</div>
 <dialog id="retreat-modal" class="plate" aria-labelledby="retreat-title">
  <h2 id="retreat-title" data-key="combat_retreat"></h2>
  <button id="stay" autofocus></button>
  <button id="confirm-retreat" data-key="combat_retreat"></button>
 </dialog>
</div>
`;

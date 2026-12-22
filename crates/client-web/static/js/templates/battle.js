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
  <button id="recenter" aria-keyshortcuts="C Home" hidden><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="6"/><path d="M12 2v6m0 8v6M2 12h6m8 0h6"/></svg><span></span></button>
 </section>
 <div id="view-tools">
  <button id="tactical" data-state="0" aria-keyshortcuts="T"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 12 12 4l10 8-10 8ZM7 8l10 8M7 16 17 8"/></svg><kbd>T</kbd></button>
  <button id="occluders" data-state="0" aria-keyshortcuts="O"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 20V7l5-3v16M21 20V7l-5-3v16M3 20h18"/><circle cx="12" cy="11" r="2"/><path d="M9 18v-2q3-3 6 0v2"/></svg><kbd>O</kbd></button>
 </div>
 <section id="timeline" aria-labelledby="timeline-title">
  <div id="timeline-tools"><strong id="timeline-title"></strong>
   <button id="follow-active" data-profile="0" aria-keyshortcuts="V"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 12s4-6 10-6 10 6 10 6-4 6-10 6S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/></svg></button>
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
<div id="pack-wheel" role="menu" hidden>
 <button id="pack-engage" role="menuitem"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 3 9 14m11-11-5 1L6 13l4 4 9-9ZM5 12l7 7m-4-4-5 5"/></svg><span></span></button>
 <button id="pack-codex" role="menuitem"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6Q8 3 3 4v15q5-1 9 2 4-3 9-2V4q-5-1-9 2Zm0 0v15M6 9q2 0 3 1m-3 3q2 0 3 1"/></svg><span></span></button>
</div>
<div id="resonance-badge" role="status" hidden><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 22V9l4-7 4 7v13M5 22h14M8 13h8m-4-9v5"/></svg><b></b><span></span></div>
<div id="nameplates" aria-hidden="true"></div>
<div id="previews" aria-hidden="true"></div>
<div id="turn-flash" role="status" hidden></div>
<div id="combat-floaters" aria-hidden="true"></div>
<div id="combat-result" role="dialog" aria-labelledby="outcome" hidden>
 <div id="battle-result">
 <section id="result-card" class="plate">
  <h2 id="outcome"></h2>
  <div id="result-facts"><small id="result-time"></small><b id="result-resonance" hidden></b></div>
  <div id="result-challenge" class="challenge" hidden></div>
  <b id="level-up" hidden></b>
  <div id="loot"><span id="xp"></span><span id="coins"></span><span id="seal"></span></div>
  <div id="result-xp" class="gauge"><i></i><span data-key="hud_xp"></span><b></b></div>
  <div id="relic-chest" hidden></div>
  <div id="drop-grid"><div id="drop-item" aria-live="polite" hidden></div></div>
  <ul id="result-pack" hidden></ul>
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

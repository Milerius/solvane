const transport = id => `
 <div class="speech-transport">
  <button id="${id}-replay" type="button">Replay Voice</button>
  <div class="voice-wave" id="${id}-wave" aria-hidden="true">${[3,8,6,12,5,14,9,6,15,12,7,10,5,7,4].map(h=>'<i style="--h:'+h+'"></i>').join('')}</div>
  <select id="${id}-voice" aria-label="Voice mode"><option value="voice">Voice</option><option value="chimes">Chimes</option><option value="silent">Silent</option></select>
  <select id="${id}-pace" aria-label="Subtitle speed"><option value="32">Measured</option><option value="54">Brisk</option><option value="0">Instant</option></select>
  <button id="${id}-auto" aria-pressed="false" title="Auto-advance straight dialogue only" hidden>Auto</button>
  <button id="${id}-advance" type="button" aria-label="Reveal or continue"><kbd>Space</kbd> ›</button>
 </div>
 <span class="speech-reader" aria-live="polite" id="${id}-accessible"></span>`;

export default String.raw`
<dialog id="quest-modal" class="plate conversation" aria-labelledby="quest-speaker" aria-describedby="quest-accessible">
 <section class="speech-pane">
  <div class="row">
   <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
   <div><small id="quest-chapter"></small><h2 id="quest-speaker"></h2><small id="quest-role"></small></div>
   <button id="quest-close" data-label="close">×</button>
  </div>
  <b id="quest-beat"></b><p id="quest-line" class="speech-line" aria-hidden="true"></p>
  ${transport('quest')}
 </section>
 <section id="quest-card">
  <div class="speech-rubric">Chronicles · Quest</div>
  <h3 id="quest-title"></h3><p id="quest-goal"></p><div id="quest-rewards"></div>
  <div role="status" id="quest-note"></div>
  <div id="quest-actions">
   <button id="quest-lore" hidden>Local lore</button>
   <button id="quest-action" class="primary" autofocus></button>
  </div>
 </section>
</dialog>
<dialog id="npc-modal" class="plate conversation" aria-labelledby="npc-name" aria-describedby="npc-accessible">
 <section class="speech-pane">
  <div class="row"><svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
   <div><small id="npc-region"></small><h2 id="npc-name"></h2></div>
   <button id="npc-close" data-label="close" autofocus>×</button>
  </div>
  <p id="npc-dialogue" class="speech-line" aria-hidden="true"></p>
  ${transport('npc')}
 </section>
</dialog>
<dialog id="altar-modal" class="plate" aria-labelledby="altar-title">
 <div class="row"><svg class="crest"><use href="#sun"/></svg>
  <div><small data-key="region_valdoria"></small><h2 id="altar-title" data-key="altar_title"></h2></div>
  <button data-key="close" autofocus></button>
 </div>
 <div id="wallet"></div>
 <div id="recipes"></div>
 <div role="status" id="altar-note"></div>
</dialog>
<div class="plate" id="turn-hint" data-key="fitting_turn" hidden></div>
<aside id="fitting" class="plate" aria-labelledby="fit-title" hidden>
 <div class="row"><svg class="crest"><use href="#sun"/></svg><h2 id="fit-title" data-key="fitting_title"></h2>
  <small id="guest" data-key="auth_guest_badge"></small><button id="dismiss" data-label="close">×</button></div>
 <label for="display-name" data-key="fitting_name"></label>
 <input id="display-name" autocomplete="off" spellcheck="false" maxlength="40">
 <div id="orders">
  <button data-class="0" data-key="hero_aegiswarden" data-glb="hero_aegiswarden.glb"></button>
  <button data-class="1" data-key="hero_riftweaver" data-glb="hero_riftweaver.glb"></button>
  <button data-class="2" data-key="hero_hearthdruid" data-glb="hero_hearthdruid.glb"></button>
  <button data-class="3" data-key="hero_golemsmith" data-glb="hero_golemsmith.glb"></button>
  <button data-class="4" data-key="hero_briarhex" data-glb="hero_briarhex.glb"></button>
  <button data-class="6" data-key="hero_galeblade" data-glb="hero_galeblade.glb"></button>
 </div>
 <div id="dyes">
  <div class="dye"><span data-key="dye_skin"></span></div>
  <div class="dye"><span data-key="dye_hair"></span></div>
  <div class="dye"><span data-key="dye_primary"></span></div>
  <div class="dye"><span data-key="dye_accent"></span></div>
 </div>
 <fieldset id="equipment">
  <legend data-key="equip_title"></legend>
  <small id="fitting-note" data-caption="previewNote" hidden>Preview only · Equip saved pieces in your bag [I].</small>
  <div id="equip-helm" role="group" data-label="equip_helm"><span data-key="equip_helm"></span></div>
  <div id="equip-weapon" role="group" data-label="equip_weapon"><span data-key="equip_weapon"></span></div>
  <div id="equip-offhand" role="group" data-label="equip_offhand"><span data-key="equip_offhand"></span></div>
  <div id="equip-cloak" role="group" data-label="equip_cloak"><span data-key="equip_cloak"></span></div>
 </fieldset>
 <div class="row" id="edit-actions">
  <button id="shuffle"><svg viewBox="0 0 24 24"><path d="M3 6h3c6 0 6 12 12 12h3m-3-3 3 3-3 3M3 18h3q2 0 4-3m4-6q2-3 4-3h3m-3-3 3 3-3 3"/></svg><span data-key="fitting_shuffle"></span></button>
  <button id="save" data-key="fitting_save"></button>
 </div>
 <button id="fit-upgrade" class="upgrade" data-key="auth_upgrade_btn" aria-haspopup="dialog"></button>
</aside>
`;

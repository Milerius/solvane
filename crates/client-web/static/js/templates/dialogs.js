export default String.raw`
<dialog id="quest-modal" class="plate" aria-labelledby="quest-speaker" aria-describedby="quest-line">
 <div class="row">
  <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
  <div><small id="quest-chapter"></small><h2 id="quest-speaker"></h2><small id="quest-role"></small></div>
  <button id="quest-close" data-label="close">×</button>
 </div>
 <div aria-live="polite"><b id="quest-beat"></b><p id="quest-line"></p></div>
 <section id="quest-card">
  <h3 id="quest-title"></h3><p id="quest-goal"></p><div id="quest-rewards"></div>
 </section>
 <div role="status" id="quest-note"></div>
 <div id="quest-actions">
  <button id="quest-lore" hidden>Local lore</button>
  <button id="quest-action" class="primary" autofocus></button>
 </div>
</dialog>
<dialog id="npc-modal" class="plate" aria-labelledby="npc-name">
 <div class="row"><svg class="crest"><use href="#sun"/></svg>
  <div><small id="npc-region"></small><h2 id="npc-name"></h2></div>
 </div>
 <p id="npc-dialogue"></p>
 <button data-key="close" autofocus></button>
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

import { drawers, linked, methods } from './social.js?v=32';

export default String.raw`
<main id="frontend" inert>
 <div id="ribbon">
  <div id="stage-heading" class="utility">
   <button id="chars-back"><span aria-hidden="true">←</span><span data-key="chars_back_realms"></span></button>
   <button id="studio-back"><span aria-hidden="true">←</span><span data-key="studio_back"></span></button>
   <h2 id="studio-title" data-key="studio_title" tabindex="-1"></h2>
   <b id="stage-realm"></b>
  </div>
  <div id="account-pill" class="utility">
   <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="8" r="4"/><path d="M4 21a8 7 0 0116 0"/></svg>
   <button class="account-name" id="account-menu" aria-haspopup="dialog" aria-controls="identity-modal"></button>
   <button class="upgrade" data-key="auth_upgrade_btn" aria-haspopup="dialog"></button>
  </div>
  <div id="front-tools" class="utility">
   <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></svg>
   <select id="front-language" data-label="language">
    <option value="en">English</option><option value="fr">Français</option><option value="es">Español</option>
    <option value="pt">Português</option><option value="ja">日本語</option>
   </select>
   <button id="front-sound" aria-pressed="true" data-label="audio_on">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 9h4l6-5v16l-6-5H2z" fill="currentColor"/><path class="waves" d="M16 8q4 4 0 8M19 4q7 8 0 16"/><path class="silent" d="M16 9l6 6m-6 0 6-6"/></svg>
   </button>
   <button id="realm-logout" class="logout" data-key="auth_logout"></button>
  </div>
 </div>
 <section id="screen-auth" aria-labelledby="game-title">
  <div id="wordmark">
   <svg id="compass" viewBox="0 0 320 96" aria-hidden="true">
    <defs>
     <linearGradient id="sunlight" x2="0" y2="1"><stop stop-color="#fff5be"/><stop offset=".46" stop-color="#f6ca69"/><stop offset="1" stop-color="#b87520"/></linearGradient>
     <g id="plume">
      <path d="M4 49h32l8-4 8 4h60M56 49q18-1 35-12t35 0M75 49q18 1 32 12t24 1"/>
      <path fill="url(#sunlight)" d="M62 43q18-15 35-14-13 9-35 14Zm26 11q9 2 17 10-10 2-17-10Zm-53-5 9-5 9 5-9 5z"/>
      <circle cx="111" cy="49" r="3" fill="#ffefb5"/>
     </g>
    </defs>
    <g stroke="#ffdf8d" stroke-width="1.3"><use href="#plume"/><use href="#plume" transform="translate(320 0) scale(-1 1)"/></g>
    <g transform="translate(160 48)" stroke="#ffde88">
     <circle r="35" fill="#162e39" stroke="url(#sunlight)" stroke-width="3"/>
     <circle r="30" stroke-width="1"/><circle r="26" stroke-width="2.5" stroke-dasharray="1 4.1"/>
     <path d="M-31-31 0-14 31-31 14 0 31 31 0 14-31 31-14 0Z" fill="#ba7932"/>
     <path d="M0-46 9-10 42 0 9 10 0 46-9 10-42 0-9-10Z" fill="url(#sunlight)"/>
     <path d="M0-42V0l8-10ZM38 0H0l9 9ZM0 42V0l-8 9ZM-38 0H0l-9-9Z" fill="#fff3bc" stroke="none"/>
     <circle r="13" fill="#10524e"/><path d="M0-9 6 0 0 9-6 0Z" fill="#ffefad"/><path d="M0-7V7l5-7Z" fill="#e69231" stroke="none"/>
    </g>
   </svg>
   <h1 id="game-title" data-key="game_title">Solvane</h1>
   <p data-key="game_subtitle"></p>
  </div>
  <div id="auth-card" class="parchment">
   <div id="auth-tabs" role="group" aria-labelledby="game-title">
    <button id="signin-tab" aria-controls="signin-form" aria-pressed="true" data-key="auth_tab_signin"></button>
    <button id="register-tab" aria-controls="register-form" aria-pressed="false" data-key="auth_tab_register"></button>
   </div>
   <div class="notice" role="status" id="auth-note"></div>
   <form id="signin-form" class="credentials" method="post">
    <label><span data-key="auth_identifier"></span><input name="identifier" autocomplete="username" autocapitalize="none" spellcheck="false" required></label>
    <label><span data-key="auth_password"></span><input name="password" type="password" autocomplete="current-password" required></label>
    <button type="submit" class="primary" data-key="auth_signin_btn"></button>
   </form>
   <form id="register-form" class="credentials" method="post" hidden>
    <label><span data-key="auth_username"></span><input name="username" autocomplete="username" autocapitalize="none" spellcheck="false" required></label>
    <label><span data-key="auth_email_opt"></span><input name="email" type="email" autocomplete="email"></label>
    <label><span data-key="auth_password"></span><input name="password" type="password" autocomplete="new-password" required></label>
    <button type="submit" class="primary" data-key="auth_register_btn"></button>
   </form>
   <div class="divider" data-key="auth_or"></div>
   ${methods('login')}
   <button id="play-guest">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 21v-9a7 7 0 1 1 14 0v9m-17 0h20M12 2v5M3 6l3 2m15-2-3 2M8 14l4-4 4 4-4 4Z"/></svg>
    <span data-key="auth_guest_btn"></span>
   </button>
  </div>
 </section>
 <section id="screen-realms" class="parchment" aria-labelledby="realms-title">
  <div id="directory-heading">
   <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
   <div><h2 id="realms-title" data-key="realms_title" tabindex="-1"></h2><p data-key="realms_subtitle"></p></div>
   <button id="realm-refresh">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 11a8 8 0 0114-5l2 3m-5-1 5 1 1-5M20 13a8 8 0 01-14 5l-2-3m5 1-5-1-1 5"/></svg>
    <span data-key="realm_refresh"></span>
   </button>
  </div>
  <div id="realm-grid" role="group" aria-labelledby="realms-title"></div>
  <div id="realm-actions">
   <div id="realm-note" class="notice" role="status"></div>
   <button id="realm-enter" class="primary" disabled>
    <span data-key="realm_enter"></span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12h17m-7-7 7 7-7 7"/></svg>
   </button>
  </div>
 </section>
 <section id="screen-chars" class="stage" aria-labelledby="chars-title">
  <div class="stage-layout">
   <div id="char-stage" class="stage-bar" hidden>
    <div id="char-identity" aria-live="polite">
     <strong id="char-name"></strong>
     <span id="char-summary"></span>
    </div>
    <div>
     <div id="char-poses" class="segments" role="group" data-label="studio_pose"></div>
     <small data-key="studio_drag_hint"></small>
    </div>
   </div>
   <div id="roster" class="parchment">
    <div class="panel-heading">
     <h2 id="chars-title" tabindex="-1" data-key="chars_title"></h2>
     <b id="chars-slots" data-label="chars_slots"></b>
    </div>
    <div id="chars-empty">
     <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
     <h3 data-key="chars_empty_title"></h3>
     <p data-key="chars_empty_desc"></p>
    </div>
    <div id="char-list" role="group" aria-labelledby="chars-title"></div>
    <div id="chars-note" class="notice" role="status"></div>
    <button id="chars-create"><span aria-hidden="true">+</span><span data-key="chars_create_btn"></span></button>
    <small id="chars-full" data-key="chars_roster_full" hidden></small>
    <button id="chars-enter" class="primary" hidden>
     <span data-key="chars_enter_world"></span><span aria-hidden="true">→</span>
    </button>
   </div>
  </div>
 </section>
 <section id="screen-studio" class="stage" aria-labelledby="studio-title">
  <div class="stage-layout">
   <div class="stage-bar">
    <div>
     <div id="studio-poses" class="segments" role="group" data-label="studio_pose"></div>
     <small data-key="studio_drag_hint"></small>
     <label class="studio-samples"><span data-caption="demo">Try on · Preview only</span>
      <select id="studio-samples"><option value="" data-caption="starterGear">Starter gear</option></select>
     </label>
    </div>
   </div>
   <div id="studio-panels">
    <div id="studio-orders-panel" class="parchment">
     <h2 id="order-title" class="divider" data-key="studio_choose_order"></h2>
     <div id="studio-orders" role="group" aria-labelledby="order-title"></div>
     <div id="order-bio" aria-live="polite">
      <h3 id="order-name"></h3>
      <b id="order-role" data-label="studio_role"></b>
      <div class="row">
       <span data-key="studio_element"></span><span id="order-element"></span>
       <span data-key="studio_difficulty"></span><b id="order-stars"></b>
      </div>
      <p id="order-lore"></p>
     </div>
     <h3 class="divider" data-key="studio_spells"></h3>
     <div id="studio-spells"></div>
    </div>
    <div id="studio-appearance" class="parchment">
     <div class="panel-heading">
      <h2 data-key="studio_customize"></h2>
      <button id="studio-shuffle">
       <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h3c6 0 6 12 12 12h3m-3-3 3 3-3 3M3 18h3q2 0 4-3m4-6q2-3 4-3h3m-3-3 3 3-3 3"/></svg>
       <span data-key="studio_random_look"></span>
      </button>
     </div>
     <div class="body-choice">
      <b id="silhouette-title" data-key="studio_silhouette"></b>
      <div id="studio-body" class="segments" role="group" aria-labelledby="silhouette-title">
       <button data-key="studio_silhouette_a"></button><button data-key="studio_silhouette_b"></button>
      </div>
     </div>
     <div id="features">
      <div><b data-key="studio_face"></b><div class="stepper" id="studio-face" role="group" data-label="studio_face"></div></div>
      <div><b data-key="studio_hair_style"></b><div class="stepper" id="studio-hair" role="group" data-label="studio_hair_style"></div></div>
     </div>
     <div id="studio-dyes">
      <div id="dye-zones"></div>
      <div id="studio-palette" class="palette" role="group"></div>
     </div>
     <form id="studio-form" class="credentials" method="post">
      <label for="studio-name" data-key="studio_name_label"></label>
      <div class="row">
       <input id="studio-name" name="name" autocomplete="off" spellcheck="false" maxlength="20" aria-describedby="studio-note">
       <button type="button" id="studio-random-name" data-key="studio_random_name"></button>
      </div>
      <div id="studio-note" class="notice" role="alert"></div>
      <button type="submit" class="primary" id="studio-confirm" data-key="studio_confirm"></button>
     </form>
    </div>
   </div>
  </div>
 </section>
</main>
<dialog id="delete-char-modal" class="parchment" aria-labelledby="delete-title" aria-describedby="delete-target delete-warn">
 <h2 id="delete-title" data-key="chars_delete_title"></h2>
 <div id="delete-target"></div>
 <p id="delete-warn" data-key="chars_delete_warn"></p>
 <form id="delete-form" class="credentials" method="post">
  <input id="delete-name" name="confirm_name" data-label="chars_delete_placeholder" autocomplete="off" autocapitalize="none" spellcheck="false" autofocus>
  <div id="delete-note" class="notice" role="alert"></div>
  <div class="row">
   <button id="delete-cancel" type="button"></button>
   <button id="delete-confirm" type="submit" data-key="chars_delete_confirm"></button>
  </div>
 </form>
</dialog>
<dialog id="upgrade-modal" class="parchment" aria-labelledby="upgrade-title" aria-describedby="upgrade-desc">
 <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
 <h2 id="upgrade-title" data-key="auth_upgrade_title"></h2>
 <p id="upgrade-desc" data-key="auth_upgrade_desc"></p>
 <div class="notice" role="status" id="upgrade-note"></div>
 <form id="upgrade-form" class="credentials" method="post">
  <label><span data-key="auth_username"></span><input name="username" autocomplete="username" autocapitalize="none" spellcheck="false" required autofocus></label>
  <label><span data-key="auth_email_opt"></span><input name="email" type="email" autocomplete="email"></label>
  <label><span data-key="auth_password"></span><input name="password" type="password" autocomplete="new-password" required></label>
  <button type="submit" class="primary" data-key="auth_upgrade_btn"></button>
  <button type="button" id="cancel-upgrade" data-key="close"></button>
 </form>
</dialog>
${drawers}
<dialog id="system-modal" aria-labelledby="system-title">
 <svg class="crest" aria-hidden="true"><use href="#sun"/></svg>
 <h2 id="system-title" data-key="menu_title"></h2>
 <div id="system-profile">
  <b class="account-name"></b><span id="current-realm"></span>
  <button class="upgrade" data-key="auth_upgrade_btn" aria-haspopup="dialog"></button>
 </div>
 <section id="system-links"><button id="link-menu" aria-controls="identity-modal" aria-haspopup="dialog"><b data-caption="linked">Linked Identities &amp; Wallet</b> <span aria-hidden="true">›</span></button>
  ${linked('menu')}
 </section>
 <div class="notice" role="status" id="system-note"></div>
 <button id="resume" class="primary" data-key="menu_resume" autofocus></button>
 <button id="replay-arrival" hidden>Replay Arrival</button>
 <button id="char-switch" data-key="menu_switch_character"></button>
 <button id="realm-switch" data-key="realm_switch"></button>
 <button id="dev-toggle" data-key="menu_dev_tools" aria-pressed="false"></button>
 <div id="hint" data-key="controls_hint"></div>
 <button id="system-logout" class="logout" data-key="auth_logout"></button>
</dialog>
`;

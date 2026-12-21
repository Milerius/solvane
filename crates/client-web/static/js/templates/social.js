export const names={facebook:'Facebook',google:'Google',steam:'Steam',apple:'Apple',twitch:'Twitch',discord:'Discord'};
const marks={
  facebook:'<circle cx="12" cy="12" r="11" fill="#1877f2"/><path fill="white" d="M13.8 23v-8h2.7l.5-3h-3.2v-2c0-1 .4-1.6 1.7-1.6H17V5.6l-2.4-.2c-2.7 0-4.4 1.6-4.4 4.5V12H7.4v3h2.8v8Z"/>',
  google:'<path fill="#4285f4" d="M22.6 12.2c0-.7-.1-1.5-.2-2.2H12v4.2h5.9a5 5 0 0 1-2.2 3.3l3.6 2.8a10.7 10.7 0 0 0 3.3-8.1Z"/><path fill="#34a853" d="M12 23a10.8 10.8 0 0 0 7.3-2.7l-3.6-2.8c-3.7 2.4-8 .4-9.5-3.4l-3.7 2.8A11 11 0 0 0 12 23Z"/><path fill="#fbbc04" d="m6.2 14.1-3.7 2.8a11 11 0 0 1 0-9.8l3.7 2.8a7 7 0 0 0 0 4.2Z"/><path fill="#ea4335" d="M2.5 7.1A11 11 0 0 1 19.6 4l-3.2 3A6.2 6.2 0 0 0 6.2 9.9Z"/>',
  steam:'<circle cx="12" cy="12" r="11" fill="#163050"/><g stroke="#fff" fill="none"><path d="M1 12l7 3 6-7m-6 8 8-5" stroke-width="2.2"/><circle cx="15.6" cy="8.6" r="3.5"/><circle cx="8" cy="16" r="2.4"/></g>',
  apple:'<path fill="#17191c" d="M16.4 1c.1 2.5-1.9 5-4.5 5 .1-2.4 1.8-4.6 4.5-5Zm3.9 7.5c-4.3 2.8-3.1 8 .5 9.2-1.5 3.2-3.2 5.3-5.2 5.3-1.2 0-2.4-.9-3.8-.9-1.5 0-2.6.9-3.7.9-2.7 0-5.8-6.1-5.8-10.2 0-4 2.5-6.5 5.7-6.5 1.6 0 2.8 1 4 1 1 0 2.8-1 4.3-1 1.5 0 3.1.7 4 2.2Z"/>',
  twitch:'<path fill="#8037e1" fill-rule="evenodd" d="M4 1h18v13l-6 6h-4l-4 4v-4H2V5Zm3 2v13h4v3l3-3h2l4-4V3Zm4 3h2v6h-2Zm5 0h2v6h-2Z"/>',
  discord:'<path fill="#5865f2" fill-rule="evenodd" d="M5 5l4-1 1 1.5h4L15 4l4 1c3 4 4 8 4 13l-5 3-2-2 2-1c-4 1.3-8 1.3-12 0l2 1-2 2-5-3C1 13 2 9 5 5Zm3 6a2 2.3 0 1 0 0 4.6A2 2.3 0 1 0 8 11Zm8 0a2 2.3 0 1 0 0 4.6A2 2.3 0 1 0 16 11Z"/>'
};
export const methods=scope=>`
 <div class="identity-actions" id="${scope}-actions">
  <div class="provider-strip" role="group" aria-label="Social providers">
  ${Object.entries(names).map(([id,name])=>`<button type="button" id="${scope}-${id}" title="${name}"
    aria-label="${scope==='link'?'Link':'Continue with'} ${name}"><svg aria-hidden="true" viewBox="0 0 24 24">${marks[id]}</svg></button>`).join('')}
  </div>
  <button type="button" id="${scope}-privy" class="privy-trigger" aria-haspopup="dialog">
   <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m4 7 14-4v4M3 9c0-1 1-2 2-2h15v14H5a2 2 0 0 1-2-2ZM20 12h-5a2 2 0 0 0 0 4h5"/></svg>
   <span data-caption="${scope==='link'?'linkWallet':'launcher'}">${scope==='link'?'Link Privy / Wallet':'Continue with Privy / Wallet'}</span>
  </button>
  <div class="notice" role="status" id="${scope}-status"></div>
 </div>`;
export const linked=scope=>`
 <div class="linked-accounts">
  <div class="identity-badges" id="${scope}-badges"></div>
  <button type="button" class="wallet-copy" id="${scope}-copy" hidden aria-label="Copy verified wallet address">
   <code id="${scope}-wallet"></code>
   <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M15 5V3H4v12h2"/></svg>
  </button>
  <small role="status" id="${scope}-copy-status"></small>
 </div>`;
export const drawers=`
<dialog class="parchment identity-drawer" id="identity-modal" aria-labelledby="identity-title">
 <div class="row"><h2 id="identity-title" data-caption="linked">Linked Identities &amp; Wallet</h2><button id="identity-close" aria-label="Close">×</button></div>
 ${linked('account')}
 <div class="divider" id="link-title">Link Identity</div>
 ${methods('link')}
 <details id="password-options">
  <summary data-caption="changePassword">Change password</summary>
  <form id="reset-form" class="credentials">
   <label><span data-caption="currentPassword">Current password</span><input id="current-password" type="password" autocomplete="current-password" required></label>
   <label><span data-caption="newPassword">New password</span><input id="new-password" type="password" autocomplete="new-password" required></label>
   <button class="primary" type="submit" data-caption="changePassword">Change password</button>
  </form>
 </details>
</dialog>
<dialog class="parchment identity-drawer" id="privy-modal" aria-labelledby="privy-title">
 <div class="row"><h2 id="privy-title" data-caption="walletTitle">Privy / Wallet</h2><button id="privy-close" aria-label="Close">×</button></div>
 <form id="privy-form" class="credentials">
  <label>Email<input id="privy-email" type="email" autocomplete="email" required></label>
  <label id="code-label" hidden><span data-caption="securityCode">Verification code</span><input id="privy-code" autocomplete="one-time-code" inputmode="numeric" disabled></label>
  <button class="primary" id="privy-verify" type="submit">Send code</button>
  <button id="privy-back" data-caption="tryAgain" type="button" hidden>Change email or resend</button>
 </form>
 <div class="divider" data-key="auth_or"></div>
 <button id="privy-passkey" data-caption="passkey" type="button">Use a passkey</button>
 <button id="privy-wallet" data-caption="walletConnect" type="button">Connect browser wallet</button>
 <details id="dev-proof" hidden>
  <summary>Local development · Signed Privy tokens</summary>
  <form id="proof-form" class="credentials" autocomplete="off">
   <label>Access token<input id="access-proof" type="password" autocomplete="off" required></label>
   <label>Identity token (optional)<input id="identity-proof" type="password" autocomplete="off"></label>
   <button class="primary" type="submit">Verify with server</button>
  </form>
 </details>
 <div class="notice" role="status" id="privy-status"></div>
</dialog>`;

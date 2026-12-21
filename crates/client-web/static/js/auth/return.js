const query=new URLSearchParams(location.search);
history.replaceState(null,'',location.pathname);
if(window.opener) {
  window.opener.postMessage({
    type:'privy-return',code:query.get('privy_oauth_code'),state:query.get('privy_oauth_state')
  },location.origin);
  window.close();
}

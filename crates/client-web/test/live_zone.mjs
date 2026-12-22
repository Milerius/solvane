import { execFileSync, spawn } from 'node:child_process';
import { generateKeyPairSync, randomBytes, sign } from 'node:crypto';
import { mkdir, mkdtemp, copyFile, rm, symlink } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
const http=globalThis.fetch;
const client=fileURLToPath(new URL('../',import.meta.url));
export const appId='solvane-launcher-test';
const {privateKey,publicKey}=generateKeyPairSync('ec',{namedCurve:'P-256'});
const key={...publicKey.export({format:'jwk'}),kid:'launcher',alg:'ES256'};
export function signed(user,links) {
  const now=Math.floor(Date.now()/1000);
  const claims={iss:'privy.io',iat:now,nbf:now,exp:now+300,sub:'did:privy:'+user,
    aud:appId,sid:'same-session',linked_accounts:links && JSON.stringify(links)};
  const encode=data=>Buffer.from(JSON.stringify(data)).toString('base64url');
  const data=encode({alg:'ES256',kid:key.kid,typ:'JWT'})+'.'+encode(claims);
  const signature=sign('sha256',Buffer.from(data),{key:privateKey,dsaEncoding:'ieee-p1363'});
  return data+'.'+signature.toString('base64url');
}
export async function server(t,mode='prod',published) {
  const cwd=await mkdtemp(join(client,'.contract-'));
  let child;
  t.after(async()=>{
    if(child?.pid && child.exitCode===null && !child.signalCode) {
      const stopped=once(child,'exit');
      child.kill('SIGTERM');
      const timer=setTimeout(()=>child.kill('SIGKILL'),4000);
      try { await stopped; } finally { clearTimeout(timer); }
    }
    await rm(cwd,{recursive:true,force:true});
  });
  await mkdir(join(cwd,'data/content'),{recursive:true});
  if(published) await symlink(fileURLToPath(published),join(cwd,'dist'),'dir');
  for(const name of ['spells','drops','monsters']) {
    const file='data/content/'+name+'.toml';
    await copyFile(join(client,'../..',file),join(cwd,file));
  }
  child=spawn(join(client,'../../target/debug/server-zone'),[],{cwd,env:{
    BIND_ADDR:'127.0.0.1:0',DB_PATH:join(cwd,'client.db'),RUST_MIN_STACK:'8388608',
    SOLVANE_ENV:mode,...(mode==='prod'?{SOLVANE_ED25519_SEED:randomBytes(32).toString('base64url')}:
      {SESSION_SECRET:randomBytes(32).toString('base64url')}),
    PRIVY_APP_ID:appId,SOLVANE_PRIVY_JWKS_JSON:JSON.stringify({keys:[key]})
  },stdio:['ignore','pipe','inherit']});
  const lines=createInterface({input:child.stdout});
  const origin=await new Promise((resolve,reject)=>{
    child.once('error',reject);
    child.once('exit',()=>reject(Error('server-zone exited before /health')));
    lines.on('line',line=>{
      const match=line.match(/listening on (http:\/\/127\.0\.0\.1:\d+)/);
      if(match) resolve(match[1]);
    });
  });
  const send=(path,options)=>http(origin+path,{...options,signal:AbortSignal.timeout(7000)});
  // Precondition in the isolated, throwaway ledger only. The child owns all
  // payments and title changes via the same HTTP handlers as the live realm.
  send.seedAchievements=()=>{
    execFileSync('sqlite3',[join(cwd,'client.db'),`INSERT INTO character_achievements(char_id,achievement_id,unlocked_at)
      VALUES(1,'skiff',unixepoch()),(1,'backstab',unixepoch());`]);
  };
  return send;
}

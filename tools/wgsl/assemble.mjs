// Validate the exact source concatenation used by the runtime.
import {readFile} from 'node:fs/promises';
import {fetchShaders} from '../../crates/client-web/static/js/gpu/pipelines.js';
import {fetchCinema} from '../../crates/client-web/static/js/gpu/cinema_sources.js';

const files=[];
async function load(url) {
  const name=url.split('/').pop().split('?')[0];
  files.push(name);
  const source=await readFile(new URL('../../assets/shaders_wgsl/'+name,import.meta.url),'utf8');
  return {ok:true,text:async()=>source};
}

const classic=await fetchShaders(load);
const cinema=await fetchCinema(classic,load);
process.stdout.write(JSON.stringify({files,classic,cinema}));

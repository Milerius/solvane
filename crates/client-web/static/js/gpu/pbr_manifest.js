// The only allowed origins and file names are derived from the foundry contract.
// Keep this module in the optional Worker graph, away from first paint.
export const ids=['limestone_cobbles','mossy_cliff_strata','honey_cedar_planks','sun_meadow_loam'];
export const detailIds=['couture_twill','stitched_leather','hammered_metal','limestone_ashlar',
  'sunlit_plaster_stucco','terracotta_slate_roof','furrowed_bark','veined_leaf_blossom'];
const detailPhysical=[[.38,1.15,0],[.28,1.35,0],[.24,1.12,0],[2.88,42,0],
  [2.16,6.4,0],[2.52,69,0],[1.65,26,0],[1.5,4.7,0]];
export const detailQuanta=[[48,48,7,23],[15,23,7,63]];
export const rgba='rgba8unorm';
export const previewBytes=detailIds.length*gpuBytes(64,rgba);
export const formats={'bc7-rgba-unorm':'bc7','astc-4x4-unorm':'astc'};
export const mib=1024**2;
const tiers=['Fast 1K','Balanced 2K','Cinema 4K'];
const physical=[[2.4,33,.64],[3.2,114,.33],[1.8,19,.55],[1.6,28,.224]];
const pair=['pigment_xy','ormh'];
const triple=['albedo','normal','ormh'];
const validHash=value=>typeof value==='string' && /^[a-f0-9]{64}$/.test(value);
const tuple=(v,w)=>Array.isArray(v) && v.length===w.length && w.every((x,i)=>x===v[i]);
const vector=(v,n)=>Array.isArray(v) && v.length===n && v.every(Number.isFinite);

export function requirePbr(ok,why) {
  if(!ok) throw Error('PBR '+why);
}

export async function verifyBytes(data,digest) {
  requirePbr(validHash(digest),'invalid SHA-256');
  const hash=await crypto.subtle.digest('SHA-256',data);
  const hex=Array.from(new Uint8Array(hash),n=>n.toString(16).padStart(2,'0')).join('');
  requirePbr(hex===digest,'SHA-256 mismatch');
  return data;
}

export function gpuBytes(size,format) {
  let total=0;
  for(let n=size;n>=1;n>>=1) total+=format===rgba?8*n*n:2*Math.max(4,n)**2;
  return total;
}

function checkBasis(m,i,detail=false) {
  const props=detail?detailPhysical[i]:physical[i];
  requirePbr(m?.id===(detail?detailIds:ids)[i] && tuple([m.tileMetres,m.reliefMm,m.maxWaterline],props),'material');
  if(detail) requirePbr(m.auxiliary===(i===1?'hide':i===7?'transmission':'metal'),'auxiliary');
  requirePbr(Array.isArray(m.basis) && m.basis.length===3 &&
    m.basis.every(b=>vector(b,3) && b.every(x=>Math.abs(x)<4)),'invalid basis');
  const [,a,b]=m.basis, dot=(u,v)=>u[0]*v[0]+u[1]*v[1]+u[2]*v[2];
  requirePbr(dot(a,a)*dot(b,b)-dot(a,b)**2>1e-8,'degenerate basis');
  const sizes=!detail && i===0?[512,1024,2048,4096]:[512,1024,2048];
  requirePbr(tuple(Object.keys(m.tiers).map(Number),sizes),'unexpected tiers');
  for(const size of sizes) {
    const t=m.tiers[size];
    requirePbr(Number.isFinite(t.pxPerM) && Math.abs(t.pxPerM-size/m.tileMetres)<=.00051,'density');
    const keys=size===512?['webp']:size===1024 && !detail?['ktx2']:['webp','deliveryRecipe'];
    requirePbr(tuple(Object.keys(t).filter(k=>k!=='pxPerM').sort(),keys.sort()),'incomplete tier');
    for(const key of keys) checkMaps(m.id,t[key],size,key,detail);
  }
}

function checkReceipt(r,max) {
  requirePbr(Number.isSafeInteger(r?.bytes) && r.bytes>0 && r.bytes<=max && validHash(r.sha256),'receipt');
}

function checkSeam(s) {
  requirePbr(Number.isFinite(s?.score) && s.score>=0 && s.score<=100,'seam score');
  for(const row of [s.u,s.v]) requirePbr(vector(row,5) && row.every(x=>x>=0 && x<=255) &&
    row[0]<=1.35*row[1]+1.001 && row[0]<=3*row[2]+1.001,'seam');
}

function checkBasisSource(r,size) {
  const count=size===1024?11:1;
  requirePbr(vector(r.mipOffsets,count) && r.mipOffsets.every((n,i,a)=>
    Number.isSafeInteger(n) && n>=80+count*24+15 && n<(i?a[i-1]:r.bytes)),'KTX2 offsets');
  const error=r.mae8;
  const below=(x,limit)=>Number.isFinite(x) && x>=0 && x<limit;
  requirePbr(r.role==='ormh'?below(error?.ormhMae,5):
    below(error?.albedoMae,8) && below(error?.normalXyMae,10),'UASTC error');
  if(count===1) return;
  checkReceipt(r.prefix512,r.bytes-1);
  requirePbr(r.prefix512.bytes===r.mipOffsets[0],'KTX2 prefix');
}

function checkMaps(id,list,size,key,detail) {
  const roles=key==='webp' && !detail?triple:pair;
  requirePbr(Array.isArray(list) && tuple(list.map(r=>r.role),roles),'incomplete or duplicate roles');
  for(const r of list) {
    const label=size===512?'512':(size/1024)+'k';
    const name=id+'_'+label+'_'+r.role+'.'+key;
    requirePbr(key==='deliveryRecipe'?!('file' in r):r.file===name,'unsafe path');
    checkReceipt(r,Math.min(16*mib,4*size*size));
    checkSeam(r.seam);
    if(key!=='webp') checkBasisSource(r,size);
  }
}

function budgets(doc,length) {
  const {budget,materials}=doc;
  const sum=(n,name,field='bytes')=>materials.reduce((v,m)=>v+
    (m.tiers[n]?.[name]??[]).reduce((a,r)=>a+(field==='bytes'?r.bytes:r.prefix512.bytes),0),0);
  let basis=sum(1024,'ktx2'), webp=0;
  const local=basis, prefix=sum(1024,'ktx2','prefix');
  requirePbr(prefix===budget.prefix512Bytes && prefix<=2.5*mib && budget.prefix512CapMiB===2.5,'prefix cap');
  for(const [i,tier] of tiers.entries()) {
    const b=budget[tier], n=1024<<i;
    const sizes=materials.map((_,j)=>j?Math.min(n,2048):n);
    const total=format=>sizes.reduce((a,s)=>a+gpuBytes(s,format),0);
    basis+=sum(n,'deliveryRecipe');
    webp+=sum(i?n:512,'webp');
    requirePbr(tuple(b.extents,sizes) && b.maxAnisotropy===(i===2?16:8) &&
      b.uploadBytesPerFrame===(mib/2<<i) && b.gpuRgba8Bytes===total(rgba) &&
      b.gpuBlockBytes===total('bc7') && b.basisCapMiB===[9,30,48][i] &&
      b.webpCapMiB===[1.5,13,20][i] && basis===b.basisBytes && basis<=b.basisCapMiB*mib &&
      webp===b.webpBytes && webp<=b.webpCapMiB*mib,'budget '+tier);
  }
  requirePbr(doc.assetBytes===local+webp && doc.packLimitBytes===28*mib && doc.packBytes<=28*mib &&
    doc.packBytes===doc.assetBytes+length && length>0 && length<=65536,'pack bytes');
}

export function validateManifest(doc,length=doc?.packBytes-doc?.assetBytes) {
  requirePbr(doc?.schema==='solvane.pbr.v1' && doc.bootBytes===0 && doc.wasmBytes===0,'schema');
  const {stream,sampler,ormhWebp,materials,channels}=doc;
  requirePbr(Array.isArray(materials) && materials.length===4,'material count');
  requirePbr(doc.orientation==='Top left row first. UV repeat. Tangent +X right, +Y up, +Z out.' &&
    channels.albedo==='WebP q92 RGB sRGB unlit' &&
    channels.normal==='WebP q92 linear RG OpenGL XY * 0.5 + 0.5. B is preview Z only.' &&
    channels.ormh==='Linear R AO, G perceptual roughness, B metallic, A height_puddle. Low pools first.' &&
    channels.pigment_xy==='Linear RG biased tangent XY, BA pigment weights 2 and 1' &&
    ormhWebp.encoding==='lossless straight RGBA' && tuple(ormhWebp.quantizationDenominators,[15,23,255,63]),
    'channel encoding');
  requirePbr(stream.format==='KTX2 UASTC LDR 4x4 + Zstandard, linear UNORM' &&
    tuple(stream.targets,Object.keys(formats)) && tuple(stream.upperLevels,[2048,4096]) &&
    stream.requests===2 && stream.uploadsPerFrameBytes===2*mib && sampler.address==='repeat' &&
    [sampler.min,sampler.mag,sampler.mipmap].every(f=>f==='linear'),'stream');
  materials.forEach((m,i)=>checkBasis(m,i));
  budgets(doc,length);
  return doc;
}

// Its own digest and budget allow an incomplete detail release to fall back
// independently. The terrain v1 revision and all of its wire caps stay intact.
export function validateDetail(doc,length=doc?.packBytes-doc?.assetBytes) {
  requirePbr(doc?.schema==='solvane.pbr.detail.v1' && doc.bootBytes===0 && doc.wasmBytes===0,'detail schema');
  const {materials,channels,quantizationDenominators:q}=doc;
  requirePbr(Array.isArray(materials) && materials.length===detailIds.length,'detail count');
  requirePbr(doc.encoding==='lossless straight RGBA' && doc.orientation==='top left, repeat, tangent +Y up' &&
    channels?.pigment_xy==='normal XY, minor, major' && channels.ormh==='AO, roughness, auxiliary, height' &&
    Array.isArray(q) && q.length===2 && q.every((x,i)=>tuple(x,detailQuanta[i])),'detail encoding');
  checkReceipt(doc.preview,previewBytes);
  requirePbr(doc.preview.file==='detail_64.bin' && doc.preview.bytes===previewBytes,'preview');
  let total=previewBytes,starters=previewBytes;
  materials.forEach((m,i)=>{
    checkBasis(m,i,true);
    for(const n of [512,1024,2048]) for(const r of m.tiers[n].webp) {
      total+=r.bytes;
      if(n===512) starters+=r.bytes;
    }
  });
  requirePbr(doc.assetBytes===total && doc.packLimitBytes===48*mib && doc.packBytes<=48*mib &&
    doc.packBytes===total+length && length>0 && length<=65536 &&
    doc.starterBytes===starters && starters<=4*mib,'detail budget');
  return doc;
}

export function blockFile(id,size,role,format) {
  return id+'_'+(size/1024)+'k_'+role+'.'+formats[format]+'.bin';
}

export function validateBlocks(index,manifest,format) {
  const entries=index[formats[format]];
  const detail=manifest.schema==='solvane.pbr.detail.v1';
  const totals=[0,0,0,0];
  requirePbr(Object.keys(entries).length===(detail?4*detailIds.length:18),'block count');
  for(const {id,tiers} of manifest.materials) {
    for(const n of [1024,2048,4096]) {
      if(!tiers[n]) continue;
      for(const src of tiers[n].ktx2??tiers[n].deliveryRecipe) {
        const r=entries[blockFile(id,n,src.role,format)];
        checkReceipt(r,(n===1024?gpuBytes(n,format)/2:n*n)+65536);
        requirePbr(r.source===src.sha256,'stale blocks');
        if(n===1024) {
          checkReceipt(r.prefix512,r.bytes-1);
          totals[0]+=r.prefix512.bytes;
        }
        for(let i=1;i<4;i++) if(n<=(512<<i)) totals[i]+=r.bytes;
      }
    }
  }
  const caps=detail?[5.5,22,86,86]:[2.5,9,30,48];
  requirePbr(totals.every((n,i)=>n<=caps[i]*mib),'block wire cap');
  return entries;
}

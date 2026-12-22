import { detailQuanta, requirePbr } from './pbr_manifest.js?v=32';

const byte=x=>Math.round(Math.max(0,Math.min(1,x))*255);
const linear=x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4;
const srgb=x=>x<=.0031308?12.92*x:1.055*x**(1/2.4)-.055;

function projection(basis) {
  return basis.slice(1).map(axis=>{
    const d=axis.reduce((sum,n)=>sum+n*n,0);
    return axis.map(n=>n/d);
  });
}

function weights(out,i,r,g,b,axes) {
  const [a,c]=axes;
  out[i+3]=byte(a[0]*r+a[1]*g+a[2]*b);
  out[i+2]=byte(c[0]*r+c[1]*g+c[2]*b);
}

export function paint(target,albedo,basis,offset=0) {
  const axes=projection(basis), [r,g,b]=basis[0];
  for(let i=0;i<albedo.length;i+=4) {
    weights(target,offset+i,albedo[i]/255-r,albedo[i+1]/255-g,albedo[i+2]/255-b,axes);
  }
}

// The packed pigment lanes are weights in sRGB space. Average the reconstructed
// linear colors, not the weights. Feed unresolved normal variance into roughness.
function linearTable([origin,major,minor]) {
  return [0,1,2].map(j=>{
    const table=new Float32Array(65536);
    for(let i=0;i<table.length;i++) {
      const color=origin[j]+(i>>8)*major[j]/255+(i&255)*minor[j]/255;
      table[i]=linear(Math.max(0,Math.min(1,color)));
    }
    return table;
  });
}

export function downsample(pigment,ormh,size,basis,channels=linearTable(basis)) {
  const next=new Uint8Array(size*size), scalars=new Uint8Array(size*size);
  const [origin]=basis, axes=projection(basis);
  for(let y=0;y<size;y+=2) for(let x=0;x<size;x+=2) {
    let nx=0,ny=0,nz=0,r=0,g=0,b=0,ao=0,rough=0,metal=0,h=0;
    for(let j=0;j<4;j++) {
      const i=4*((y+(j>>1))*size+x+(j&1));
      const u=pigment[i]/127.5-1, v=pigment[i+1]/127.5-1;
      nx+=u; ny+=v; nz+=Math.sqrt(Math.max(0,1-u*u-v*v));
      const key=pigment[i+3]*256+pigment[i+2];
      r+=channels[0][key]; g+=channels[1][key]; b+=channels[2][key];
      ao+=ormh[i]; rough+=(ormh[i+1]/255)**2;
      metal+=ormh[i+2]; h+=ormh[i+3];
    }
    const p=y*size+2*x, length=Math.sqrt(nx*nx+ny*ny+nz*nz);
    next[p]=byte(.5+.5*nx/Math.max(1e-6,length));
    next[p+1]=byte(.5+.5*ny/Math.max(1e-6,length));
    weights(next,p,srgb(r/4)-origin[0],srgb(g/4)-origin[1],srgb(b/4)-origin[2],axes);
    scalars[p]=Math.round(ao/4);
    scalars[p+1]=byte(Math.sqrt(rough/4+.42*Math.max(0,1-length/4)));
    scalars[p+2]=Math.round(metal/4);
    scalars[p+3]=Math.round(h/4);
  }
  return [next,scalars];
}

// The baker uses numpy.rint on float32. At a half step (42.5 in the
// 48-step tangent grid), the even byte is the canonical WebP value.
function grid(steps) {
  return steps.map(d=>{
    const lane=new Uint8Array(256);
    for(let i=0;i<=d;i++) {
      const v=Math.fround(Math.fround(i/d)*255);
      const n=Math.floor(v);
      lane[v-n===.5 && !(n&1)?n:Math.round(v)]=1;
    }
    return lane;
  });
}
const exact=grid([15,23,255,63]);
const detailGrids=detailQuanta.map(grid);

export function checkScalars(data) {
  for(let i=0;i<data.length;i+=4) {
    // The full 8-bit metallic channel includes filtered bronze nail edges on cedar.
    requirePbr(exact[0][data[i]] && exact[1][data[i+1]] && exact[3][data[i+3]],
      'changed straight WebP channels');
  }
}

export function checkDetail(data,lane) {
  const q=detailGrids[lane];
  for(let i=0;i<data.length;i++) requirePbr(q[i&3][data[i]],'changed straight detail channels');
}

async function stripes(bytes,size,role,consume) {
  if(typeof ImageDecoder==='function') {
    try { return await decodedStripes(bytes,size,role,consume); }
    catch(error) {
      if(!globalThis.OffscreenCanvas || !globalThis.createImageBitmap) throw error;
    }
  }
  const {bitmapStripes}=await import('./pbr_bitmap.js?v=32');
  return bitmapStripes(bytes,size,(stripe,i)=>{
    if(role==='ormh') checkScalars(stripe);
    consume(stripe,i);
  });
}

// Use bounded stripes and reject platforms that lose any straight ORMH bit.
async function decodedStripes(bytes,size,role,consume) {
  const decoder=new ImageDecoder({type:'image/webp',data:bytes,colorSpaceConversion:'none'});
  let frame;
  try {
    const {image,complete}=await decoder.decode({frameIndex:0});
    frame=image;
    requirePbr(complete && frame.codedWidth===size && frame.codedHeight===size,'WebP dimensions');
    const height=Math.min(size,64), stripe=new Uint8Array(4*size*height);
    const native=frame.format==='BGRA' || frame.format==='RGBA';
    const rgb=native?{}:{format:'RGBA'};
    for(let y=0;y<size;y+=height) {
      const rect={x:0,y,width:size,height};
      const layout=await frame.copyTo(stripe,{rect,...rgb,layout:[{offset:0,stride:size*4}]});
      requirePbr(layout.length===1 && layout[0].stride===size*4,'RGBA layout');
      if(frame.format==='BGRA') for(let i=0;i<stripe.length;i+=4) {
        const blue=stripe[i];
        stripe[i]=stripe[i+2];
        stripe[i+2]=blue;
      }
      if(role==='ormh') checkScalars(stripe);
      consume(stripe,y*size*4);
    }
  } finally {
    frame?.close();
    decoder.close();
  }
}

export async function* webpLevels(material,size,base,read,decode=stripes) {
  // The original cedar tier stores 1K as KTX2 only. The WebGL2 Fast array
  // uses straight RGBA, so take the linear 1K mip from the verified 2K image.
  if(material.id==='honey_cedar_planks' && size===1024 && base===512) {
    for await(const plane of webpLevels(material,2048,512,read,decode)) {
      if(plane.level===1) yield {...plane,level:0};
    }
    return;
  }
  const maps=material.tiers[size].webp, {basis}=material;
  if(material.auxiliary) {
    // Both WebPs are already linear data textures. Avoid color conversion,
    // alpha association and an extra projection onto the pigment plane.
    const pair=[];
    for(const [lane,map] of maps.entries()) {
      const pixels=new Uint8Array(size*size*4);
      await decode(await read(map),size,map.role,(stripe,i)=>{
        checkDetail(stripe,lane);
        pixels.set(stripe,i);
      });
      if(base===size/2) yield {level:0,lane,data:pixels};
      else pair.push(pixels);
    }
    if(pair.length) yield* mipChain(pair,size,base,basis);
    return;
  }
  const pigment=new Uint8Array(size*size*4);
  await decode(await read(maps[0]),size,'albedo',(stripe,i)=>paint(pigment,stripe,basis,i));
  await decode(await read(maps[1]),size,'normal',(stripe,i)=>{
    for(let j=0;j<stripe.length;j+=4) {
      pigment[i+j]=stripe[j];
      pigment[i+j+1]=stripe[j+1];
    }
  });
  const topOnly=base===size/2;
  if(topOnly) yield {level:0,lane:0,data:pigment};
  const ormh=new Uint8Array(size*size*4);
  await decode(await read(maps[2]),size,'ormh',(stripe,i)=>ormh.set(stripe,i));
  if(topOnly) {
    yield {level:0,lane:1,data:ormh};
    return;
  }
  requirePbr(size<=2048,'4K requires a resident 2K tail');
  yield* mipChain([pigment,ormh],size,base,basis);
}

function* mipChain(layers,size,base,basis) {
  const channels=linearTable(basis);
  for(let n=size,level=0;n>base;n>>=1,level++) {
    // Generate the next pair before ownership transfers to the GPU thread.
    const next=n/2>base && n>1?downsample(...layers,n,basis,channels):null;
    for(let lane=0;lane<2;lane++) yield {level,lane,data:layers[lane]};
    layers=next;
  }
}

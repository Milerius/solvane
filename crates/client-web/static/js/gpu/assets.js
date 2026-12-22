import { bind } from './pipelines.js?v=32';

// The GLB parser in Rust has checked the layout, skin weights and indices.
// Share one GPU allocation for the packed attributes and u16 indices of a
// whole pack. Never retain a view into a growable WASM memory across calls.
const names=['POSITION','NORMAL','COLOR_0','TEXCOORD_0','JOINTS_0','WEIGHTS_0','TANGENT'];
const widths=[12,12,4,8,4,4,16];
const decoder=new TextDecoder();

function geometry(device,id,bytes,zero) {
  const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
  const length=view.getUint32(12,true), start=28+length;
  const {bufferViews,accessors,meshes}=JSON.parse(decoder.decode(bytes.subarray(20,20+length)));
  let end=0;
  function range(index,stride) {
    const {bufferView,byteOffset=0,count}=accessors[index];
    const block=bufferViews[bufferView];
    const offset=(block.byteOffset??0)+byteOffset, size=count*stride;
    if(block.byteStride || offset%Math.min(stride,4) || byteOffset+size>block.byteLength ||
       !Number.isSafeInteger(offset+size) || offset<0 || size<=0 || start+offset+size>bytes.length) {
      throw Error('Invalid GPU accessor');
    }
    end=Math.max(end,offset+size);
    return {offset,size,count};
  }
  if(meshes.length>256) throw Error('GPU mesh limit');
  const draws=meshes.map(mesh=>{
    if(mesh.primitives.length>256) throw Error('GPU primitive limit');
    return mesh.primitives.map(({attributes,indices,material})=>{
      const kind=id===7?'botanical':id===6 || id===9?'cast':id>=16?'hero':'world';
      const index=range(indices,2);
      const inputs=names.map((name,i)=>{
        const accessor=attributes[name];
        return accessor===undefined?null:range(accessor,widths[i]);
      });
      // Rigid actors have no weights. The shader takes its rigid branch and
      // ignores these inputs. Supply a legal zero stream for both attributes.
      if(kind==='hero' || kind==='cast') {
        const size=inputs[0].count*4;
        if(size>zero.size) throw Error('Rigid vertex limit');
        inputs[4]??={buffer:zero,offset:0,size};
        inputs[5]??={buffer:zero,offset:0,size};
      }
      let radius=0;
      if(kind==='botanical') {
        const {offset,size}=inputs[0];
        for(let i=start+offset;i<start+offset+size;i+=12) {
          const x=view.getFloat32(i,true), y=view.getFloat32(i+4,true), z=view.getFloat32(i+8,true);
          radius=Math.max(radius,x*x+y*y+z*z);
        }
      }
      const {min,max}=accessors[attributes.POSITION];
      const mount=mesh.name?.startsWith('Mount_');
      const cloak=kind==='hero' && /^(Equip_Cloak_|cloak_)/.test(mesh.name);
      const clump=kind==='botanical' && mesh.name?.startsWith('Cluster_');
      return {id,kind,name:mesh.name,index,inputs,material,min,max,clump,mount,cloak,radius:Math.sqrt(radius)};
    });
  });
  const size=Math.ceil(end/4)*4;
  if(!size || size>device.limits.maxBufferSize || start+size>bytes.length) throw Error('GPU geometry size');
  const usage=GPUBufferUsage.VERTEX|GPUBufferUsage.INDEX|GPUBufferUsage.COPY_DST;
  const buffer=device.createBuffer({label:'GLB '+id,usage,size});
  device.queue.writeBuffer(buffer,0,bytes.subarray(start,start+size));
  for(const mesh of draws) for(const draw of mesh) draw.buffer=buffer;
  return {draws,buffer};
}

// Leave the 10 by 17 m Solmere aperture open once the tide pool is resident.
// The last rectangle is the temporary cover for the streaming interval.
function sea(device) {
  const positions=[],indices=[];
  for(const [x,z,r,b] of [
    [-150,-150,19,150],[29,-150,150,150],[19,-150,29,-6.5],[19,10.5,29,150],[19,-6.5,29,10.5]
  ]) {
    const i=positions.length/3;
    positions.push(x,-.38,z, x,-.38,b, r,-.38,b, r,-.38,z);
    indices.push(i,i+1,i+2,i,i+2,i+3);
  }
  const size=positions.length*4, offset=size*2;
  const normals=positions.map((_,i)=>Number(i%3===1));
  const usage=GPUBufferUsage.VERTEX|GPUBufferUsage.INDEX|GPUBufferUsage.COPY_DST;
  const buffer=device.createBuffer({label:'Open sea',usage,size:offset+indices.length*2});
  device.queue.writeBuffer(buffer,0,Float32Array.from(positions.concat(normals)));
  device.queue.writeBuffer(buffer,offset,Uint16Array.from(indices));
  const inputs=[{offset:0,size},{offset:size,size}];
  const index={offset,size:indices.length*2,count:indices.length};
  return {buffer,draws:[[{buffer,inputs,index,kind:'water',id:15}]]};
}

function image(device,bitmap,pixel,srgb=false) {
  const {TEXTURE_BINDING,COPY_DST,RENDER_ATTACHMENT}=GPUTextureUsage;
  const size=bitmap?[bitmap.width,bitmap.height]:[1,1];
  if(size.some(n=>!(n>0 && n<=device.limits.maxTextureDimension2D))) throw Error('GPU texture limit');
  const mipLevelCount=bitmap && typeof createImageBitmap==='function'?
    1+Math.min(3,Math.floor(Math.log2(Math.min(...size)))):1;
  const texture=device.createTexture({
    size,mipLevelCount,format:srgb?'rgba8unorm-srgb':'rgba8unorm',
    usage:TEXTURE_BINDING|COPY_DST|RENDER_ATTACHMENT
  });
  if(bitmap) device.queue.copyExternalImageToTexture({source:bitmap,flipY:false},
    {texture,premultipliedAlpha:false},size);
  else device.queue.writeTexture({texture},Uint8Array.from(pixel),{},size);
  return texture;
}

// Start the resizes before the uploader closes the decoded PNG. Restrict
// sampling to level zero until the whole gutter-safe chain is ready. Some
// WebKit versions ignore resize options, so verify dimensions before copying.
async function mipChain(device,texture,source,current) {
  const jobs=Array.from({length:texture.mipLevelCount-1},async (_,i)=>{
    const level=i+1, width=source.width>>level, height=source.height>>level;
    const bitmap=await createImageBitmap(source,{
      resizeWidth:width,resizeHeight:height,resizeQuality:'high',
      premultiplyAlpha:'none',colorSpaceConversion:'none'
    });
    try {
      if(!current() || bitmap.width!==width || bitmap.height!==height) return false;
      device.queue.copyExternalImageToTexture({source:bitmap,flipY:false},
        {texture,mipLevel:level,premultipliedAlpha:false},[width,height]);
      return true;
    } finally { bitmap.close(); }
  });
  return (await Promise.all(jobs)).every(Boolean);
}

export function createAssets(device,shadow) {
  const linear={minFilter:'linear',magFilter:'linear'};
  const zero=device.createBuffer({label:'Rigid joints',size:65536*4,usage:GPUBufferUsage.VERTEX});
  const packs=new Map([[15,sea(device)]]);
  const materials=new Map();
  let epoch=0;
  function invalidate() {
    materials.clear();
    epoch++;
  }
  const common=[
    device.createSampler({...linear,mipmapFilter:'linear',addressModeU:'repeat',addressModeV:'repeat'}),
    null,null,null,null,shadow,device.createSampler({...linear,compare:'less-equal'})
  ];
  const neutral=[
    image(device,null,[255,255,255,255],true),image(device,null,[128,128,255,255]),
    image(device,null,[0,0,0,0])
  ].map(t=>t.createView());
  const fallback=[
    [128,128,128,0],[128,128,255,0],[255,255,255,0],null,[255,255,255,0],[128,110,85,255]
  ].map(pixel=>pixel && image(device,null,pixel).createView());

  function evict(id) {
    const asset=packs.get(id);
    if(!asset) return;
    asset.buffer?.destroy();
    for(const texture of asset.textures??[]) texture.destroy();
    packs.delete(id);
    invalidate();
  }
  function stage(id,bytes,maps) {
    // The existing WebGL-only sprite sheet has no WGSL binding.
    if(id===51 || packs.has(id)) return;
    const asset=id>=48?{}:geometry(device,id,bytes,zero);
    const images=id>=48?[maps]:id>=16?maps:[];
    if(id>=16 && id<48 && images.length!==3) throw Error('Incomplete GPU atlas');
    asset.textures=images.map((bitmap,i)=>image(device,bitmap,null,id<48 && i===0));
    asset.views=asset.textures.map(t=>t.createView({mipLevelCount:1}));
    packs.set(id,asset);
    invalidate();
    const current=()=>packs.get(id)===asset;
    asset.textures.forEach((texture,i)=>{
      if(texture.mipLevelCount===1) return;
      void mipChain(device,texture,images[i],current).then(ready=>{
        if(!ready || !current()) return;
        asset.views[i]=texture.createView();
        invalidate();
      }).catch(()=>{}); // The complete base-level view remains usable.
    });
  }
  function nature(i) { return packs.get(48+i)?.views[0]??fallback[i]; }
  function slotFor(draw) {
    const plant=draw?.kind==='botanical', textured=draw?.kind==='hero';
    return plant?(draw.material===1?52:53):textured?draw.id:0;
  }
  function resources(slot) {
    const maps=slot>0 && slot<48?packs.get(slot).views:neutral;
    const entries=[...common,...maps,nature(slot===52?4:5)];
    for(let i=0;i<3;i++) entries[1+i]=nature(i);
    return entries;
  }
  function material(group,draw) {
    const slot=slotFor(draw);
    let bySlot=materials.get(group);
    if(!bySlot) materials.set(group,bySlot=new Map());
    if(!bySlot.has(slot)) bySlot.set(slot,bind(device,group,resources(slot)));
    return bySlot.get(slot);
  }
  function mesh(id) {
    return packs.get(id>>>16)?.draws?.[(id>>>8)&255]?.[id&255];
  }
  function bed(view,sun=common[5]) {
    common[4]=view;
    common[5]=sun;
    invalidate();
  }
  return {stage,evict,mesh,material,bed,resources,slotFor,get epoch(){return epoch},retire:()=>packs.clear()};
}

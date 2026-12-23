import { createBuffers, particleCount } from './buffers.js?v=32';
import { createAssets } from './assets.js?v=32';
import { spellBatch } from './spells.js?v=32';

// Wire values in render3d/webgpu/packet.rs.
const COLOR=1, SHADOW=2, WATER=4, CASCADE=8, AMBIENT=16, CROWN=32;
const masks=[COLOR,COLOR|SHADOW,WATER,CASCADE,CROWN|SHADOW];

function targets(device,format,size) {
  const {RENDER_ATTACHMENT,COPY_SRC,COPY_DST,TEXTURE_BINDING}=GPUTextureUsage;
  const scene=device.createTexture({label:'Opaque color and height',size,format,usage:RENDER_ATTACHMENT|COPY_SRC});
  const bed=device.createTexture({label:'Resolved bed',size,format,usage:COPY_DST|TEXTURE_BINDING});
  const depth=device.createTexture({label:'Scene depth',size,format:'depth32float',usage:RENDER_ATTACHMENT});
  return {
    scene,bed,size,color:scene.createView(),depth:depth.createView(),
    destroy() { scene.destroy(); bed.destroy(); depth.destroy(); }
  };
}

function renderPass(encoder,label,depth,color,loadOp='clear') {
  return encoder.beginRenderPass({
    label,
    colorAttachments:color?[{view:color,loadOp,storeOp:'store',clearValue:[0,0,0,1]}]:[],
    depthStencilAttachment:{view:depth,depthClearValue:1,depthLoadOp:loadOp,depthStoreOp:'store'}
  });
}

// Keep the command objects across frames, but rebuild the ordered lists for
// each frozen frame. Only foliage may consume unordered GPU visibility IDs.
function drawLists(assets,data) {
  const draws=[], opaque=[], casters=[], distant=[], water=[], cascades=[], crowns=[], culled=[];
  const ambient={start:0,count:0};
  function batches(commands,models,n,frame) {
    opaque.length=casters.length=distant.length=water.length=cascades.length=crowns.length=culled.length=ambient.count=0;
    for(let i=0;i<commands.length;i+=6) {
      const first=commands[i+1],indices=commands[i+2],start=commands[i+3],count=commands[i+4],mask=commands[i+5];
      if(mask===AMBIENT) {
        if(ambient.count || commands[i] || first || indices!==4 || !count || start+count>particleCount) {
          throw Error('Invalid GPU particle range');
        }
        ambient.start=start;
        ambient.count=count;
        continue;
      }
      const mesh=assets.mesh(commands[i]);
      if(!mesh || !indices || !count || first+indices>mesh.index.count || start+count>n ||
         !masks.includes(mask)) throw Error('Invalid GPU draw range');
      // Rings, bells and paired door leaves share indexed geometry. Bind
      // their adjacent instance ranges together, keeping each surface mode.
      const spine=mesh.id===8 || mesh.id===10;
      const prev=opaque.at(-1);
      if(spine && mask===COLOR && prev?.mesh===mesh && prev.first===first &&
         prev.indices===indices && prev.start+prev.count===start) {
        prev.count+=count;
        continue;
      }
      const draw=draws[i/6]??={};
      draw.mesh=mesh;
      draw.first=first;
      draw.indices=indices;
      draw.start=start;
      draw.count=count;
      draw.batch=null;
      if(mask&SHADOW) casters.push(draw);
      // The dungeon's combined masonry already casts into all cascades.
      else if(mask===COLOR && !spine) distant.push(draw);
      if(mask&COLOR) {
        if(mesh.kind==='botanical') {
          draw.batch=data.culling(culled.length,mesh,models,n,start,count,first,indices);
          culled.push(draw.batch);
        }
        opaque.push(draw);
      } else if(mask===WATER) water.push(draw);
      else if(mask&CROWN) crowns.push(draw);
      else {
        const p=12*n+start*4;
        // Both cloud banks reuse the open sea mesh. Keep their submitted order
        // ahead of every waterfall falling past them.
        draw.distance=mesh.id===15?Number.MAX_VALUE:(models[p]-frame[32])**2+(models[p+1]-frame[33])**2+(models[p+2]-frame[34])**2;
        cascades.push(draw);
      }
    }
    if(culled.length) data.uploadSpheres(n);
    cascades.sort((a,b)=>b.distance-a.distance);
  }

  return {batches,opaque,casters,distant,water,cascades,crowns,culled,ambient};
}

function encoding(pipelines,assets,data,culled) {
  function select(pass,program,mesh,batch) {
    const {pipeline,groups}=program;
    pass.setPipeline(pipeline);
    pass.setBindGroup(0,data.frame.group(groups[0]));
    if(groups.length>1) {
      pass.setBindGroup(1,assets.material(groups[1],mesh));
      pass.setBindGroup(2,data.group(groups[2],batch));
    }
  }

  function compute(encoder,timestampWrites) {
    for(const batch of culled) encoder.clearBuffer(batch.args.buffer,4,4);
    const pass=encoder.beginComputePass({label:'Visibility and particles',timestampWrites});
    for(const batch of culled) {
      select(pass,pipelines.cull,null,batch);
      pass.dispatchWorkgroups(Math.ceil(batch.candidates.size/(4*64)));
    }
    select(pass,pipelines.step_particles);
    pass.dispatchWorkgroups(Math.ceil(particleCount/64));
    pass.end();
  }

  function indexed(pass,list,variant) {
    let last, material, storage;
    for(const {mesh,indices,count,first,start,batch} of list) {
      const program=pipelines[variant==='shadow'?mesh.kind+'_shadow':variant??mesh.kind];
      const indirect=variant!=='shadow' && batch;
      const {groups,slots}=program;
      if(program!==last) {
        pass.setPipeline(program.pipeline);
        pass.setBindGroup(0,data.frame.group(groups[0]));
        last=program;
        material=storage=null;
      }
      const textures=assets.material(groups[1],mesh);
      const instances=data.group(groups[2],indirect||null);
      if(material!==textures) pass.setBindGroup(1,material=textures);
      if(storage!==instances) pass.setBindGroup(2,storage=instances);
      for(let i=0;i<slots.length;i++) {
        const input=mesh.inputs[slots[i]];
        pass.setVertexBuffer(i,input.buffer??mesh.buffer,input.offset,input.size);
      }
      pass.setIndexBuffer(mesh.buffer,'uint16',mesh.index.offset,mesh.index.size);
      if(indirect) pass.drawIndexedIndirect(batch.args.buffer,0);
      else pass.drawIndexed(indices,count,first,0,start);
    }
  }

  return {compute,indexed,select};
}

function classic(env,draw) {
  const {device,format,context,canvas,pipelines,assets,data,lists,spells}=env;
  const {RENDER_ATTACHMENT,TEXTURE_BINDING,COPY_DST}=GPUTextureUsage;
  const sun=device.createTexture({
    label:'Sun',size:[2048,2048],format:'depth32float',usage:RENDER_ATTACHMENT|TEXTURE_BINDING
  });
  const shadow=sun.createView();
  const {batches,opaque,casters,water,cascades,crowns,ambient}=lists;
  const {compute,indexed,select}=draw;
  let surface, drawable=false;
  function resize(w,h) {
    drawable=w>0 && h>0;
    if(!drawable) return;
    if(Math.max(w,h)>device.limits.maxTextureDimension2D) throw Error('GPU surface limit');
    if(surface && canvas.width===w && canvas.height===h) return;
    canvas.width=w;
    canvas.height=h;
    context.configure({device,format,alphaMode:'opaque',usage:RENDER_ATTACHMENT|COPY_DST});
    const next=targets(device,format,[w,h]);
    assets.bed(next.bed.createView(),shadow);
    surface?.destroy();
    surface=next;
  }

  function submit(frame,feet,models,surfaces,bones,commands) {
    if(!drawable || !surface) return false;
    const n=data.upload(frame,feet,models,surfaces,bones,commands);
    batches(commands,models,n,frame);
    const encoder=device.createCommandEncoder({label:'World frame'});
    compute(encoder);
    const depth=renderPass(encoder,'Shadows',shadow);
    indexed(depth,casters,'shadow');
    depth.end();
    const scene=renderPass(encoder,'Opaque',surface.depth,surface.color);
    indexed(scene,opaque);
    scene.end();
    encoder.copyTextureToTexture({texture:surface.scene},{texture:surface.bed},surface.size);
    const final=renderPass(encoder,'Water, FX and sky',surface.depth,surface.color,'load');
    indexed(final,water,'water');
    indexed(final,cascades,'cascade');
    if(ambient.count) {
      select(final,pipelines.fx);
      final.draw(4,ambient.count,0,ambient.start);
    }
    select(final,pipelines.sky);
    final.draw(3);
    // The crown depth would reject the sky, so composite leaves over it.
    indexed(final,crowns,'crown_depth');
    indexed(final,crowns,'crown');
    if(spells.count) {
      select(final,pipelines.spell);
      spells.draw(final);
    }
    final.end();
    encoder.copyTextureToTexture({texture:surface.scene},{texture:context.getCurrentTexture()},surface.size);
    device.queue.submit([encoder.finish()]);
    return true;
  }
  function dispose() {
    surface?.destroy();
    sun.destroy();
    assets.bed(null,null);
  }
  const stats=()=>({mode:'low',size:surface?.size,output:surface?.size,scale:1,shadows:1});
  return {mode:'low',resize,submit,dispose,stats};
}

export function createRenderer(device,format,context,canvas,pipelines,options) {
  const assets=createAssets(device),data=createBuffers(device),spells=spellBatch(device);
  const lists=drawLists(assets,data);
  const draw=encoding(pipelines,assets,data,lists.culled);
  const env={...options,device,format,context,canvas,pipelines,assets,data,lists,spells,visibility:draw.compute};
  const low=()=>classic(env,draw);
  let current=low(),width=0,height=0,loading,quality;
  function resize(w,h) {
    width=w;
    height=h;
    current.resize(w,h);
  }
  function replace(next) {
    current.dispose();
    current=next??low();
    current.init?.();
    current.resize(width,height);
  }
  const controls=()=>loading??=import('./quality.js?v=32').then(({qualityController})=>
    quality=qualityController(env,()=>current,replace));
  const setQuality=async name=>(await controls()).select(name);
  function submit(...args) {
    spells.upload(args[6]);
    if(quality) return quality.submit(args);
    const ok=current.submit(...args);
    if(ok && !loading) void controls().then(q=>q.start()).catch(()=>{});
    return ok;
  }
  function retire() {
    quality?.retire();
    current.dispose();
    spells.dispose();
    assets.retire();
  }
  const graphics=()=>quality?.stats()??{...current.stats(),reason:'',loading:false};
  const forecast=value=>{env.snapshot=value};
  const arrival=value=>{env.arrival=value};
  return {resize,stage:assets.stage,evict:assets.evict,submit,retire,setQuality,graphics,forecast,arrival};
}

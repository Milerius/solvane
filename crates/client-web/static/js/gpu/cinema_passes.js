import { CinemaBundles } from './cinema_bundles.js?v=32';
import { bind } from './pipelines.js?v=32';
import { pollenCount } from './cinema_scene.js?v=32';
import { palette } from './world_materials.js?v=32';

const attachment=(view,loadOp)=>({view,loadOp,storeOp:'store',clearValue:[0,0,0,0]});
function render(encoder,label,colors,depth,loadOp='clear',depthLoadOp=loadOp,clear=0,timestampWrites) {
  const descriptor={label,colorAttachments:colors.map(t=>attachment(t,loadOp)),timestampWrites};
  if(depth) descriptor.depthStencilAttachment={
    view:depth,depthClearValue:clear,depthLoadOp,depthStoreOp:'store'
  };
  return encoder.beginRenderPass(descriptor);
}

export class CinemaPasses {
  screens=new Map();
  meshes=new Map();
  bundles=new CinemaBundles();
  constructor(resources) { Object.assign(this,resources); }

  refresh(targets) {
    const {assets,stream}=this;
    if(targets===this.t && this.pack===assets.epoch && this.mip===stream.epoch) return;
    this.t=targets;
    this.pack=assets.epoch;
    this.mip=stream.epoch;
    this.bundles.clear();
    this.meshes.clear();
    this.screens.clear();
    const l=this.light;
    this.common=Object.assign(assets.resources(0),{
      4:targets.h0,5:l.shadows,20:targets.ao,21:targets.pyramid.view,22:targets.eye,
      23:targets.h0,24:targets.surface,25:targets.down[0],26:targets.up[0],
      27:l.transmit,28:l.scatter,29:l.sky,30:l.sampler,31:targets.far,32:l.agx
    });
  }

  material(layout,draw) {
    const {assets,device,t,stream}=this;
    const slot=assets.slotFor(draw?.mesh);
    const family=layout.bindings.includes(11)?draw.family:0;
    const key=slot+family*64;
    let sets=this.meshes.get(layout);
    if(!sets) this.meshes.set(layout,sets=new Map());
    if(!sets.has(key)) {
      const maps=assets.resources(slot);
      maps[4]=t.h0;
      maps[5]=this.light.shadows;
      if(layout.bindings.includes(11)) {
        const fallback=[maps[1],maps[2]];
        const [first,second,third,fourth]=palette[family];
        maps[35]=this.scene.families[family];
        maps[33]=maps[0];
        maps[0]=stream.sampler;
        [maps[1],maps[2],maps[11]]=stream.bindings(first,fallback);
        [maps[12],maps[13],maps[14]]=stream.bindings(second,fallback);
        [maps[15],maps[16],maps[17]]=stream.bindings(third,fallback);
        [maps[18],maps[19],maps[34]]=stream.bindings(fourth,fallback);
      }
      maps[20]=t.ao;
      maps[21]=t.pyramid.view;
      sets.set(key,bind(device,layout,maps));
    }
    return sets.get(key);
  }

  select(pass,name) {
    const {groups,pipeline}=this.programs[name];
    pass.setPipeline(pipeline);
    pass.setBindGroup(0,this.scene.group(groups[0]));
    pass.setBindGroup(1,this.material(groups[1]));
    if(groups[2]) pass.setBindGroup(2,name==='pollen'?this.scene.particles(groups[2]):this.data.group(groups[2]));
  }

  indexed(pass,list,suffix='',override,layer=-1) {
    let last,material,storage;
    for(const draw of list) {
      const {mesh,indices,count,first,start,batch}=draw;
      if(override==='cascade' && mesh.id===15) continue;
      const kind=mesh.cloak && !suffix?'cloak':mesh.kind;
      const program=this.programs[override??kind+suffix];
      const indirect=layer<0 && batch;
      const {groups,slots}=program;
      if(program!==last) {
        pass.setPipeline(program.pipeline);
        pass.setBindGroup(0,this.scene.group(groups[0],layer));
        last=program;
        material=storage=null;
      }
      const textures=this.material(groups[1],draw);
      const instances=this.data.group(groups[2],indirect||null);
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

  screen(encoder,label,name,target,resources={},depth,stamp) {
    const {groups,pipeline}=this.programs[name];
    const colors=Array.isArray(target)?target:[target];
    const pass=render(encoder,label,colors,depth,depth?'load':'clear',undefined,0,stamp);
    let material=this.screens.get(label);
    if(!material) {
      material=bind(this.device,groups[1],{...this.common,...resources});
      this.screens.set(label,material);
    }
    pass.setPipeline(pipeline);
    pass.setBindGroup(0,this.scene.group(groups[0]));
    pass.setBindGroup(1,material);
    pass.draw(3);
    pass.end();
  }

  compute(encoder,state) {
    this.visibility(encoder,this.timer?.begin());
    if(!state.blades && !state.pollen) return;
    const pass=encoder.beginComputePass({label:'Grass and pollen'});
    if(state.blades) {
      this.select(pass,'bend_grass');
      pass.dispatchWorkgroups(Math.ceil(state.blades/64));
    }
    if(state.pollen) {
      this.select(pass,'step_pollen');
      pass.dispatchWorkgroups(pollenCount/64);
    }
    pass.end();
  }

  depth(encoder,state) {
    const {t,lists}=this;
    for(const i of state.update) {
      const pass=render(encoder,'CSM '+i,[],this.light.layers[i],'clear','clear',1);
      this.bundles.draw(this,pass,lists.casters,'_shadow',i);
      if(i) this.bundles.draw(this,pass,lists.distant,'_shadow',i,true);
      pass.end();
    }
    const pre=render(encoder,'H0 depth',[],t.eye);
    this.bundles.draw(this,pre,lists.opaque,'_depth');
    pre.end();
    const {levels}=t.pyramid;
    this.screen(encoder,'Hi-Z 0','nearest_depth',levels[0]);
    for(let i=1;i<levels.length;i++) {
      this.screen(encoder,'Hi-Z '+i,'reduce_depth',levels[i],{21:levels[i-1]});
    }
    this.screen(encoder,'GTAO and contact','gtao_fs',t.ao);
  }

  atmosphere(encoder,f,state) {
    const {light,t}=this;
    const elevation=this.scene.camera.words[119];
    const haze=f[41]===2?f[42]:f[41]===3 ? .51*f[42] : 0;
    const weather=state.cut || Math.abs(haze-this.haze)>=.02 || this.kind!==f[41];
    if(weather) {
      this.screen(encoder,'Transmittance','transmit_fs',light.transmit);
      this.screen(encoder,'Multiple scattering','scatter_fs',light.scatter);
      this.haze=haze;
      this.kind=f[41];
    }
    if(weather || Math.abs(elevation-this.sun)>=Math.PI/720) {
      this.screen(encoder,'Rayleigh and Mie','sky_table_fs',light.sky);
      this.sun=elevation;
    }
    this.screen(encoder,'Cloud sea','clouds_fs',t.down[0]);
  }

  radiance(encoder,state) {
    const {lists,t}=this;
    const opaque=render(encoder,'H0 opaque',[t.h0,t.surface],t.eye,'clear','load');
    this.bundles.draw(this,opaque,lists.opaque);
    opaque.end();
    this.screen(encoder,'H0 sky','sky_hdr',t.h0,{},t.eye);
    if(this.cinema) this.screen(encoder,'Puddle SSR','puddle_fs',t.down[0]);
    this.screen(encoder,'Sun shafts','shafts_fs',t.up[0]);
    this.screen(encoder,'H1 bilateral resolve','resolve_fs',t.h1);
    const pass=render(encoder,'Water, FX and crowns',[t.h1],t.eye,'load');
    this.indexed(pass,lists.water,'','water');
    this.indexed(pass,lists.cascades,'','cascade');
    if(lists.ambient.count) {
      this.select(pass,'fx');
      pass.draw(4,lists.ambient.count,0,lists.ambient.start);
    }
    if(state.pollen) {
      this.select(pass,'pollen');
      pass.draw(4,pollenCount);
    }
    this.indexed(pass,lists.crowns,'','crown_depth');
    this.indexed(pass,lists.crowns,'','crown');
    if(this.spells.count) {
      this.select(pass,'spell');
      this.spells.draw(pass);
    }
    pass.end();
  }

  post(encoder,state,output) {
    const {down,up,h1,near,far}=this.t;
    let coarse=h1;
    for(let i=0;i<down.length;i++) {
      this.screen(encoder,'Bloom down '+i,'down'+i,down[i],{23:coarse});
      coarse=down[i];
    }
    for(let i=down.length-2;i>=0;i--) {
      this.screen(encoder,'Bloom up '+i,'up'+i,up[i],{23:coarse,25:down[i]});
      coarse=up[i];
    }
    if(state.gain>0) this.screen(encoder,'Dialogue bokeh','bokeh_fs',[near,far],{23:h1});
    this.screen(encoder,'AgX, FXAA and upscale','grade_fs',output,
      {23:h1,25:coarse,26:near,31:far},undefined,this.timer?.end());
    this.timer?.finish(encoder);
  }

  draw(encoder,f,state,output) {
    this.compute(encoder,state);
    this.depth(encoder,state);
    this.atmosphere(encoder,f,state);
    this.radiance(encoder,state);
    this.post(encoder,state,output);
  }
}

import { spellInputs } from './spells.js?v=32';

// The prelude has no entry point. A generation compiles seven complete modules
// once, including all shadow variants, before it can own a presentation surface.
const stages=['sky','world','hero','botanical','water_fx','spell_fx','cull_and_particles'];
export async function fetchShaders(load,signal) {
  const sources=await Promise.all(['common_frame',...stages].map(async name=>{
    const url='/assets/shaders_wgsl/'+name+'.wgsl?v=32';
    const response=await load(url,{signal});
    if(!response.ok) throw Error(name+' HTTP '+response.status);
    const text=await response.text();
    if(!text.trim()) throw Error('Empty shader '+name);
    return text;
  }));
  return stages.map((name,i)=>[name,sources[0]+'\n'+sources[i+1]]);
}

// One packed GLB accessor per input slot. The cast's fourth slot is location 4.
const attributes=[
  ['float32x3',12],['float32x3',12],['unorm8x4',4],['float32x2',8],
  ['uint8x4',4],['unorm8x4',4],['float32x4',16]
];
export function vertexInputs(slots) {
  return slots.map(slot=>{
    const [format,arrayStride]=attributes[slot];
    return {arrayStride,attributes:[{format,offset:0,shaderLocation:slot===6?2:slot}]};
  });
}
const over={
  color:{srcFactor:'src-alpha',dstFactor:'one-minus-src-alpha'},
  alpha:{srcFactor:'zero',dstFactor:'one-minus-src-alpha'}
};
const behind={
  color:{srcFactor:'dst-alpha',dstFactor:'one'},
  alpha:{srcFactor:'one',dstFactor:'zero'}
};

// Each descriptor lists only the bindings reachable from this entry pair.
// Empty intervening layouts still get a bind group when a pass is encoded.
const variants=[
  // name, source, vertex inputs, material bindings, storage bindings, blend
  ['sky','sky',[],[],[],behind],
  ['world','world',[0,1,2],[0,1,2,3,5,6],[0,4,5]],
  ['world_shadow','world',[0],[],[0,4,5]],
  // Faded crowns lay down their nearest leaves before blending one layer.
  ['crown_depth','world',[0,1,2],[0,1,2,3,5,6],[0,4,5]],
  ['crown','world',[0,1,2],[0,1,2,3,5,6],[0,4,5],over],
  ['hero','hero',[0,1,6,3,4,5],[0,5,6,7,8,9],[0,2,4,5]],
  ['hero_shadow','hero',[0,1,6,3,4,5],[],[0,2,4,5]],
  ['cast','hero',[0,1,2,4],[0,5,6,7,8,9],[0,2,4,5]],
  ['cast_shadow','hero',[0,1,2,4],[],[0,2,4,5]],
  ['botanical','botanical',[0,1,2,3],[0,5,6,10],[0,4,5]],
  ['botanical_shadow','botanical',[0,1,2,3],[0,10],[0,4,5]],
  ['water','water_fx',[0,1],[0,3,4,5,6],[0,4,5]],
  ['cascade','water_fx',[0,1],[0,3,4,5,6],[0,4,5],over],
  ['fx','water_fx',[],[],[3],over],
  ['spell','spell_fx',[],[],[],over],
  ['cull','cull_and_particles',[],[],[1,4,7,8]],
  ['step_particles','cull_and_particles',[],[],[6]]
];

const shared={cascade:'water',crown:'world',crown_depth:'world'};

function layoutFactory(device) {
  const {VERTEX:V,FRAGMENT:F,COMPUTE:C}=GPUShaderStage;
  const cache=new Map();
  function group(entries) {
    const key=JSON.stringify(entries);
    if(!cache.has(key)) cache.set(key,{
      layout:device.createBindGroupLayout({entries}),bindings:entries.map(e=>e.binding)
    });
    return cache.get(key);
  }
  function material(binding) {
    const entry={binding,visibility:F};
    if(binding===0 || binding===6) entry.sampler={type:binding?'comparison':'filtering'};
    else entry.texture={sampleType:binding===5?'depth':'float'};
    return entry;
  }
  return (name,source,textures,storage,depth,compute)=>{
    const visibility=compute?C:depth || name==='fx'?V:V|F;
    const frame=[{binding:0,visibility,buffer:{type:'uniform',minBindingSize:480}}];
    if(['world','hero','botanical'].includes(source)) frame.push({binding:1,visibility:V,buffer:{type:'uniform',minBindingSize:16}});
    const surface=(source==='world' || source==='hero') && !depth?V|F:V;
    const groups=[group(frame)];
    if(storage.length) groups.push(group(textures.map(material)),group(storage.map(binding=>({
      binding,visibility:compute?C:binding===5?surface:V,
      buffer:{type:binding>=6?'storage':'read-only-storage'}
    }))));
    return {groups,layout:device.createPipelineLayout({bindGroupLayouts:groups.map(g=>g.layout)})};
  };
}

export async function compileModules(device,sources) {
  const modules=new Map();
  await Promise.all(sources.map(async ([name,code])=>{
    const module=device.createShaderModule({label:name,code});
    const {messages}=await module.getCompilationInfo();
    const error=messages.find(m=>m.type==='error');
    if(error) throw Error(name+' line '+error.lineNum+' '+error.message);
    modules.set(name,module);
  }));
  return modules;
}

export async function buildPipelines(device,format,sources) {
  const modules=await compileModules(device,sources);
  const layoutFor=layoutFactory(device);
  const pipelines={};
  await Promise.all(variants.map(async ([name,source,slots,textures,storage,blend])=>{
    const module=modules.get(source);
    const depth=name.endsWith('_shadow'), compute=source==='cull_and_particles';
    const {groups,layout}=layoutFor(name,source,textures,storage,depth,compute);
    if(compute) {
      const pipeline=await device.createComputePipelineAsync({label:name,layout,compute:{module,entryPoint:name}});
      pipelines[name]={pipeline,groups};
      return;
    }
    const base=shared[name]??name;
    const desc={
      label:name,layout,
      vertex:{module,entryPoint:depth?name:base+'_vs',buffers:name==='spell'?spellInputs:vertexInputs(slots)},
      primitive:{topology:name==='fx'?'triangle-strip':'triangle-list'},
      depthStencil:{format:'depth32float',depthWriteEnabled:!blend,depthCompare:name==='sky' || name==='crown'?'less-equal':'less'}
    };
    if(!depth) desc.fragment={module,entryPoint:(name==='cast'?'hero':base)+'_fs',targets:[{format,blend,writeMask:name==='crown_depth'?0:15}]};
    else if(source==='botanical') desc.fragment={module,entryPoint:'botanical_depth',targets:[]};
    pipelines[name]={groups,slots,pipeline:await device.createRenderPipelineAsync(desc)};
  }));
  return pipelines;
}

export function bind(device,group,resources) {
  return device.createBindGroup({
    layout:group.layout,entries:group.bindings.map(binding=>({binding,resource:resources[binding]}))
  });
}

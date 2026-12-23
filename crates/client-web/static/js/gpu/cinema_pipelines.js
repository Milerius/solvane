import { compileModules, vertexInputs } from './pipelines.js?v=32';
import { cameraBytes } from './cinema_camera.js?v=32';
import { checked } from './cinema_errors.js?v=32';
import { spellInputs } from './spells.js?v=32';

export const hdr='rgba16float',wet='rgba8unorm',depth='depth32float',hiZ='r32float';
const over={
  color:{srcFactor:'one',dstFactor:'one-minus-src-alpha'},
  alpha:{srcFactor:'one',dstFactor:'one-minus-src-alpha'}
};
const shadow=['less',true], prepass=['greater',true], opaque=['greater-equal',false], skyDepth=['equal',false];
const late=['greater',false], blend=['greater-equal',false];
const detail=[0,1,2,5,6,11,20,21,33,35];
const layers=[12,13,14,15,16,17];
const stone=[...detail,...layers,3,18,19,34];
const actor=[...detail,...layers,7,8,9];
const water=[0,3,4,5,6];
const props=[0,4,5],rig=[0,2,4,5,10,13],leaves=[0,4,5,10,13];

function geometry(add) {
  function mesh(name,module,slots,storage,vertex,fragment,materials,alpha=[],shadowSlots=slots) {
    const vs=vertex+'_vs';
    const depthFragment=module==='world'?'ground_depth':module==='hero'?'actor_depth':'leaves_depth';
    const cutoff=module==='botanical'?'botanical_depth':null;
    const desc={module,slots,storage,vertex:vs};
    add({...desc,name:name+'_shadow',slots:shadowSlots,vertex:vertex+'_shadow',
      fragment:cutoff,materials:alpha,depth:shadow,colors:[]});
    add({...desc,name:name+'_depth',fragment:depthFragment,materials:alpha,depth:prepass,colors:[]});
    add({...desc,name,fragment,materials,depth:opaque,colors:[hdr,wet]});
    if(name==='hero') add({...desc,name:'cloak',fragment,materials,depth:opaque,colors:[hdr,wet],
      constants:{CLOAK:1}});
  }
  mesh('world','world',[0,1,2],props,'world','stone_fs',stone,[],[0]);
  mesh('hero','hero',[0,1,6,3,4,5],rig,'hero','couture_fs',actor);
  mesh('cast','hero',[0,1,2,4],rig,'cast','couture_fs',actor);
  mesh('botanical','botanical',[0,1,2,3],leaves,'leaves','leaves_fs',[...detail,10],[0,10]);
  const crown={module:'world',slots:[0,1,2],storage:props,vertex:'world_vs',materials:stone};
  add({...crown,name:'crown_depth',fragment:'ground_depth',depth:prepass,writeMask:0,materials:[]});
  add({...crown,name:'crown',fragment:'crown_fs',depth:blend,blend:over});
  const sea={module:'water',slots:[0,1],storage:props,vertex:'water_vs',fragment:'optical_fs',materials:water};
  add({...sea,name:'water',depth:prepass});
  add({...sea,name:'cascade',depth:late,blend:over});
  const fx={module:'water',storage:[3],depth:late,blend:over,topology:'triangle-strip'};
  add({...fx,name:'fx',vertex:'fx_vs',fragment:'weather_fs'});
  add({...fx,name:'pollen',vertex:'pollen_vs',fragment:'pollen_fs'});
  add({name:'spell',module:'water',vertex:'spell_vs',fragment:'spell_hdr',depth:late,blend:over,buffers:spellInputs});
  add({name:'bend_grass',module:'grass',compute:true,storage:[0,9,10,12,13]});
  add({name:'step_pollen',module:'grass',compute:true,storage:[11]});
}

function screens(add,cinema,format) {
  function screen(module,fragment,materials,options={}) {
    add({module,name:fragment,vertex:'screen_vs',fragment,materials,...options});
  }
  screen('depth','nearest_depth',[22],{colors:[hiZ]});
  screen('depth','reduce_depth',[21],{colors:[hiZ]});
  screen('depth','gtao_fs',[21,22],{colors:[wet]});
  screen('atmosphere','transmit_fs',[]);
  screen('atmosphere','scatter_fs',[27,30]);
  screen('atmosphere','sky_table_fs',[27,28,30]);
  screen('clouds','clouds_fs',[0,3,21,29,30]);
  screen('atmosphere','sky_hdr',[25,29,30],{depth:skyDepth});
  if(cinema) screen('reflections','puddle_fs',[21,22,23,24,30]);
  screen('reflections','shafts_fs',[5,6,22]);
  screen('reflections','resolve_fs',[22,23,24,25,26,29,30]);
  if(cinema) screen('lens','bokeh_fs',[22,23,30],{colors:[hdr,hdr]});
  const count=cinema?5:3;
  for(let i=0;i<count;i++) {
    screen('bloom','bloom_down',[23,30],{name:'down'+i,constants:{LEVEL:i}});
    if(i<count-1) screen('bloom','bloom_up',[23,25,30],{name:'up'+i,constants:{LEVEL:i}});
  }
  screen('grade','grade_fs',[22,23,25,26,30,31,32],{colors:[format+'-srgb']});
}

function material(binding) {
  const entry={binding,visibility:GPUShaderStage.FRAGMENT};
  if([0,6,30,33].includes(binding)) entry.sampler={type:binding===6?'comparison':'filtering'};
  else if([11,14,17,34,35].includes(binding)) entry.buffer={type:'uniform',minBindingSize:binding===35?16:64};
  else entry.texture={
    sampleType:binding===5 || binding===22?'depth':binding===21?'unfilterable-float':'float',
    viewDimension:binding===5?'2d-array':binding===32?'3d':'2d'
  };
  return entry;
}

function layouts(device) {
  const {VERTEX:V,FRAGMENT:F,COMPUTE:C}=GPUShaderStage;
  const cache=new Map();
  function group(entries) {
    const key=JSON.stringify(entries);
    if(!cache.has(key)) cache.set(key,{
      layout:device.createBindGroupLayout({entries}),bindings:entries.map(e=>e.binding)
    });
    return cache.get(key);
  }
  const view=group([480,16,cameraBytes].map((minBindingSize,binding)=>({
    binding,visibility:V|F|C,buffer:{type:'uniform',minBindingSize}
  })));
  return ({materials=[],storage,compute})=>{
    const groups=[view,group(materials.map(material))];
    if(storage) groups.push(group(storage.map(binding=>({
      binding,visibility:compute?C:V|F,
      buffer:{type:compute && binding>=10 && binding<=12?'storage':'read-only-storage'}
    }))));
    return {groups,layout:device.createPipelineLayout({bindGroupLayouts:groups.map(g=>g.layout)})};
  };
}

function renderDescriptor(spec,module,layout,cinema) {
  const {name,vertex,fragment,topology,slots=[],colors=[hdr],depth:state,blend,writeMask=15}=spec;
  const constants=vertex==='water_vs'?{WATER_BIAS:-0.0002}:{};
  const desc={label:name,layout,primitive:{topology:topology??'triangle-list'},
    vertex:{module,entryPoint:vertex,buffers:spec.buffers??vertexInputs(slots),constants}};
  if(state) desc.depthStencil={format:depth,depthCompare:state[0],depthWriteEnabled:state[1]};
  if(fragment) desc.fragment={
    module,entryPoint:fragment,constants:{CINEMA:Number(cinema),...spec.constants},
    targets:colors.map(format=>({format,blend,writeMask}))
  };
  return desc;
}

export async function buildCinema(device,format,sources,cinema) {
  const modules=await checked(device,()=>compileModules(device,sources));
  const layoutFor=layouts(device),programs={},variants=[];
  const add=desc=>variants.push(desc);
  geometry(add);
  screens(add,cinema,format);
  await checked(device,()=>Promise.all(variants.map(async spec=>{
    const {name,slots}=spec;
    const {groups,layout}=layoutFor(spec);
    const module=modules.get(spec.module);
    const pipeline=spec.compute?
      await device.createComputePipelineAsync({label:name,layout,compute:{module,entryPoint:name}}):
      await device.createRenderPipelineAsync(renderDescriptor(spec,module,layout,cinema));
    programs[name]={groups,slots,pipeline};
  })));
  return programs;
}

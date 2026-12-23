// Record the actual WebGL calls made by the published WASM. The validator
// reflects the linked pair, including uniforms optimized out of depth passes.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';

export function reflect(program, output) {
  program.uniforms = new Map();
  for (const [,name,type,size] of output.matchAll(/^(\w+): offset -?\d+, type (\w+), size (\d+)/gm)) {
    program.uniforms.set(name, {type, size:Number(size)});
  }
}

const methods = {
  '1404':'1i', '8b56':'1i', '8b5e':'1i', '8b62':'1i', '8dc1':'1i',
  '1406':'1f', '8b50':'2f', '8b51':'3f', '8b52':'4f', '8b5c':'Matrix4fv'
};

function checkUniform(current,method,[{program,name},...values]) {
  assert.ok(current===program, name+' bound on the wrong program');
  if(name==='pbr') assert.deepEqual(values,[11],'Fast array does not alias a 2D sampler');
  if (!program.uniforms) return;
  const {type,size} = program.uniforms.get(name.replace(/\[0\]$/,''));
  const suffix = methods[type];
  assert.ok(suffix && (method==='uniform'+suffix || method==='uniform'+suffix+'v'),
    name+' type '+type+' via '+method);
  if (method.endsWith('v')) {
    const data=values.at(-1), width=suffix==='Matrix4fv'?16:Number(suffix[0]);
    assert.ok(data.length%width===0 && data.length<=size*width, name+' length '+data.length);
  }
}

// The shader consumes the reciprocal camera distance and six CPU flicker
// samples. Verify their layout and the original equations on actual uploads.
function lighting() {
  let time,eye,ray;
  const f=Math.fround;
  return (name,value)=>{
    if(name==='u_clock') {
      const [t,pulse,wind]=value;
      assert.ok(Math.abs(.5+.5*Math.sin(f(f(3.2)*t))-pulse)<1e-6);
      assert.ok(Math.abs(.28*Math.sin(f(f(.8)*t))-wind)<1e-6);
    }
    if(name==='camera[0]') {
      const [x,y,z,dist,u,v,w,inv]=value;
      assert.ok(Math.abs(Math.hypot(x-u,y-v,z-w)*inv-1)<1e-5);
      assert.ok(Math.abs(dist*inv-1)<1e-5);
    }
    if(name==='u_time') time=value[0];
    if(name==='u_cam_pos') eye=[...value];
    if(name==='u_sight') {
      ray=[...value];
      const [x,y,z,inv]=ray;
      assert.ok(inv>0 && Number.isFinite(inv) && Math.abs(Math.hypot(x,y,z)-1)<1e-5);
    }
    if(name==='u_focus') {
      const along=eye.slice(0,3).map((v,i)=>v-value[i]);
      assert.ok(Math.abs(Math.hypot(...along)*ray[3]-1)<1e-5);
      assert.ok(along.every((v,i)=>Math.abs(v*ray[3]-ray[i])<1e-5));
    }
    if(name!=='u_lanterns[0]') return;
    assert.equal(value.length,24);
    for(let i=0;i<6;i++) {
      // Flicker belongs to the physical fixture. Sorting by camera distance
      // must not change its phase when two sconces exchange uniform slots.
      const [x,y,z,energy]=value.slice(i*4,i*4+4);
      if(energy===0) {
        assert.deepEqual([x,y,z],[0,0,0]);
        continue;
      }
      const phase=f(f(f(1.7)*x)+f(f(.6)*z));
      const sin=rate=>Math.sin(f(f(time*f(rate))+phase));
      const expected=.98+.025*sin(3.2)+.015*sin(5.1);
      assert.ok(Math.abs(energy-expected)<1e-6,'lantern '+i);
    }
  };
}

function instanceUploads(context,counts) {
  let arrayBuffer;
  const streams=new WeakMap();
  counts.uploadBytes=counts.fullBytes=0;
  context.vertexAttribPointer=location=>{
    if(location===8) streams.set(context.vao,arrayBuffer);
  };
  context.bindBuffer=(target,buffer)=>{ if(target===0x8892) arrayBuffer=buffer; };
  context.bufferData=(target,size)=>{
    if(target===0x8892 && typeof size==='number') arrayBuffer.data=new Uint8Array(size);
  };
  context.bufferSubData=(target,offset,data)=>{
    assert.equal(target,0x8892);
    const end=offset+data.byteLength;
    assert.ok(offset>=0 && end<=arrayBuffer.data.byteLength);
    assert.ok(offset%80===0 || offset%80===64);
    assert.equal(end%80,0);
    arrayBuffer.data.set(data,offset);
    arrayBuffer.end=end;
    counts.uploadBytes+=data.byteLength;
  };
  context.drawElementsInstanced=(_mode,_count,_type,_offset,n)=>{
    const stream=streams.get(context.vao);
    if(!stream?.end) return;
    assert.ok(stream.end<=80*n);
    const floats=new Float32Array(stream.data.buffer);
    for(let i=0;i<n;i++) assert.equal(floats[i*20+15],1,'uninitialized instance transform');
    counts.fullBytes+=80*n;
    stream.end=0;
  };
}

export function record(context) {
  const verifyLight=lighting();
  let current;
  const counts = {};
  // Keep the trace independent of how often the same state is sent.
  const digest=createHash('sha256');
  let depth=true, testing=false, cull=false, blend=false, offset=false, next=0;
  context.trace=()=>digest.digest('hex');
  context.createProgram=()=>({id:next++, state:{}});
  context.depthMask=value=>{depth=value};
  let factors;
  context.blendFunc=(a,b)=>{factors=[a,b]};
  context.blendFuncSeparate=(a,b)=>{factors=[a,b]};
  // Depth-only draws occlude. They must not count as painted geometry.
  Object.assign(context,{ink:true,occluders:0,effects:[],colorMask:red=>{context.ink=red},
    drawArraysInstanced:(primitive,start,vertices,count)=>{
      const mode=current.state.mode?.[0];
      context.effects.push([mode,context.ink]);
      if(mode===58) context.grids?.push([count,context.particles]);
      if(mode===60 && context.spells) {
        context.spellBlend=factors;
        assert.deepEqual([testing,depth,cull,blend,offset],[true,false,false,true,false]);
        assert.deepEqual([primitive,start,count],[4,0,context.particles.length/8]);
        assert.equal(vertices,context.particles[7]&4096?6:768);
        context.spells.push(context.particles);
      }
    }});
  const toggle=(cap,on)=>{
    if(cap===0xb44) cull=on;
    if(cap===0xbe2) blend=on;
    if(cap===0x8037) offset=on;
    if(cap===0xb71) testing=on;
  };
  context.enable=cap=>toggle(cap,true);
  context.disable=cap=>toggle(cap,false);
  const add=key=>{ counts[key]=(counts[key]??0)+1; };
  const handlers={};
  instanceUploads(context,counts);
  context.calls=counts;
  context.useProgram=p=>{ current=p; };
  context.getUniformLocation=(program,name)=>{
    if (program.uniforms) assert.ok(program.uniforms.has(name.replace(/\[0\]$/,'')), 'inactive '+name);
    return {program,name};
  };
  return new Proxy(context,{get(ctx,key) {
    if (typeof key!=='string') return ctx[key];
    if (Object.hasOwn(handlers,key)) return handlers[key];
    const fn=ctx[key] ?? (key.startsWith('create')?()=>({}):()=>{});
    if (typeof fn!=='function') return fn;
    const uniform=key.startsWith('uniform');
    if (!uniform && !/^(?:enable|disable|depthMask|bindVertexArray|useProgram|draw\w*|bufferSubData|bufferData)$/.test(key))
      return fn;
    return handlers[key]=function(...args) {
      if (uniform) {
        checkUniform(current,key,args);
        const {name}=args[0];
        const values=key.endsWith('v')?args.at(-1):args.slice(1);
        verifyLight(name,values);
        if(['arena','u_combat_fx','arenaRows[0]'].includes(name)) context.uniforms.set(name,[...values]);
        if((context.grids || context.spells) && name==='particles[0]') context.particles=[...values];
        if (['u_base_color','u_emissive','u_rough_metal','u_model','u_tone','u_clearance',
             'u_fx_mode','u_skinned','u_breeze','u_flash','u_dyes[0]','mode'].includes(name)) {
          current.state[name]=key.endsWith('v')?[...args.at(-1)]:args.slice(1);
        }
        add('uniforms');
        add('u:'+args[0].name);
      } else {
        if (key.startsWith('draw') && key!=='drawBuffers') {
          const {state,id}=current;
          if(context.architecture && context.ink && key==='drawElements') {
            context.architecture.push([context.vao?.file,state.u_fx_mode?.[0],state.u_model]);
          }
          const values=Object.keys(state).sort().map(k=>[k,state[k]]);
          digest.update(JSON.stringify([id,context.vao,depth,cull,blend,key,args,values]));
        }
        add(key);
      }
      return fn.apply(this,args);
    };
  }});
}

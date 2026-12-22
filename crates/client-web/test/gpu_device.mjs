// Test only. Record submitted commands and verify sizes and usages at the
// WebGPU boundary. The production pipeline descriptors and WGSL stay intact.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

function beginPass(calls,info) {
  calls.passes.push(info.label);
  calls.attachments.push(info);
  let active,indices,ended=false;
  const groups=[];
  function check() {
    assert.ok(active && !ended);
    if(active.vertex) {
      const colors=info.colorAttachments;
      assert.equal(active.fragment?.targets.length??0,colors.length,active.label+' attachment count');
      colors.forEach(({view},i)=>{
        assert.ok(view.texture.usage&GPUTextureUsage.RENDER_ATTACHMENT);
        assert.equal(view.format??view.texture.format,active.fragment.targets[i].format);
      });
      assert.equal(active.depthStencil?.format,info.depthStencilAttachment?.view.texture.format);
    }
    for(const [i,layout] of active.layout.bindGroupLayouts.entries()) {
      assert.equal(groups[i].layout,layout,'wrong group '+i+' on '+active.label);
      for(const {resource} of groups[i].entries) {
        if(resource.texture) {
          assert.notEqual(resource.texture,info.depthStencilAttachment?.view.texture);
          assert.ok(!resource.texture.retired);
          assert.ok(resource.texture.usage&GPUTextureUsage.TEXTURE_BINDING);
          for(const {view} of info.colorAttachments??[]) {
            if(view.texture!==resource.texture) continue;
            const first=resource.baseMipLevel??0;
            const end=first+(resource.mipLevelCount??resource.texture.mipLevelCount??1);
            const target=view.baseMipLevel??0;
            assert.ok(target<first || target>=end,'read/write alias in '+info.label);
          }
        }
        if(resource.buffer) assert.ok(!resource.buffer.retired);
      }
    }
  }
  return {
    setPipeline(p) { active=p; },
    setBindGroup(id,g) { groups[id]=g; },
    setVertexBuffer(i,buffer,offset,size) {
      assert.ok(buffer.usage&GPUBufferUsage.VERTEX);
      assert.ok(active.vertex.buffers[i] && offset%4===0 && offset+size<=buffer.size);
    },
    setIndexBuffer(buffer,type,offset,size) {
      assert.ok(buffer.usage&GPUBufferUsage.INDEX);
      assert.equal(type,'uint16');
      indices=buffer.label;
      assert.ok(offset%2===0 && offset+size<=buffer.size);
    },
    drawIndexed(...parameters) {
      check();
      calls.draws.push([active.label,...parameters]);
      calls.indexed?.push([indices,info.label,...parameters]);
    },
    drawIndexedIndirect(buffer,offset) {
      check();
      assert.ok(buffer.usage&GPUBufferUsage.INDIRECT);
      assert.equal(buffer.size,20);
      assert.equal(offset,0);
      calls.draws.push([active.label,'indirect',buffer]);
    },
    draw(...parameters) { check(); calls.draws.push([active.label,...parameters]); },
    dispatchWorkgroups(n) { check(); calls.dispatches.push([active.label,n]); },
    end() { ended=true; }
  };
}

function recordQueue(calls,options) {
  return {
    writeBuffer(buffer,offset,data,start=0,size=data.length-start) {
      assert.ok(!buffer.retired && (buffer.usage&GPUBufferUsage.COPY_DST));
      const bytes=size*data.BYTES_PER_ELEMENT;
      assert.ok(offset%4===0 && bytes%4===0 && offset+bytes<=buffer.size);
      assert.ok(start>=0 && start+size<=data.length);
      calls.writes.push([buffer.label,offset,bytes]);
    },
    onSubmittedWorkDone:()=>options.fence??Promise.resolve(),
    writeTexture({texture,mipLevel=0,origin=[0,0]},data,layout,size) {
      assert.ok(!texture.retired && (texture.usage&GPUTextureUsage.COPY_DST));
      const compressed=/^(astc|bc7)/.test(texture.format);
      const block=compressed?4:1;
      const extent=Math.max(block,texture.size[0]>>mipLevel);
      assert.ok(origin[1]%block===0 && size[1]%block===0 && size[0]===extent);
      assert.ok(origin[1]+size[1]<=Math.max(block,texture.size[1]>>mipLevel));
      const pitch=size[0]*(compressed?4:texture.format==='rgba16float'?8:4);
      assert.equal(layout.bytesPerRow??4,pitch);
      assert.equal(data.length,pitch*(size[1]/block)*(size[2]??1));
      calls.uploads.push([texture.label,mipLevel,origin[1],data.length]);
    },
    copyExternalImageToTexture({source,flipY},{texture,mipLevel=0,premultipliedAlpha},size) {
      assert.ok(texture.usage&GPUTextureUsage.RENDER_ATTACHMENT);
      assert.ok(!texture.retired && mipLevel<texture.mipLevelCount);
      assert.equal(flipY,false);
      assert.equal(premultipliedAlpha,false);
      assert.deepEqual(size,texture.size.map(n=>n>>mipLevel));
      calls.images.push([source,texture.format,mipLevel]);
    },
    submit(batch) {
      if(options.failSubmit) throw Error('Queue failure');
      assert.deepEqual(batch,['commands']);
      calls.submit++;
    }
  };
}

function mockDevice(limits,calls,lost,listeners,options) {
  const makeTexture=desc=>{
    const texture={...desc,createView:options=>({texture,...options}),destroy:()=>{texture.retired=true}};
    calls.textures.push(texture);
    return texture;
  };
  async function pipeline(desc) {
    calls.stages.push(desc);
    if(options.failPipeline===desc.label) throw Error('Rejected '+desc.label);
    for(const entry of [desc.vertex,desc.fragment,desc.compute].filter(Boolean)) {
      assert.ok(entry.module.code.includes('fn '+entry.entryPoint+'('),entry.entryPoint);
    }
    return desc;
  }
  const scopes=[];
  return {
    limits,lost:lost.promise,features:new Set(options.features),
    addEventListener(name,fn) { listeners[name]=fn; },
    destroy() { calls.destroyed++; lost.resolve({reason:'destroyed'}); },
    pushErrorScope(type) { scopes.push(type); },
    async popErrorScope() { return scopes.pop()==='validation'?options.validation:null; },
    createShaderModule(desc) {
      calls.modules.push(desc);
      return {...desc,getCompilationInfo:async()=>({messages:desc.label===options.compileError?
        [{type:'error',lineNum:42,message:'compilation failed'}]:[]})};
    },
    createRenderPipelineAsync:pipeline,createComputePipelineAsync:pipeline,
    createBindGroupLayout:desc=>desc,createPipelineLayout:desc=>desc,
    createBindGroup(desc) {
      const {entries,layout}=desc;
      assert.deepEqual(entries.map(e=>e.binding),layout.entries.map(e=>e.binding));
      for(const [i,{resource:r}] of entries.entries()) {
        const {buffer,texture,sampler}=layout.entries[i];
        if(buffer) {
          const uniform=buffer.type==='uniform';
          assert.ok(!r.buffer.retired);
          assert.equal(r.offset%(uniform?limits.minUniformBufferOffsetAlignment:limits.minStorageBufferOffsetAlignment),0);
          assert.ok(r.size>0 && r.offset+r.size<=r.buffer.size);
          assert.ok(r.buffer.usage&(uniform?GPUBufferUsage.UNIFORM:GPUBufferUsage.STORAGE));
          if(uniform) assert.equal(r.size,buffer.minBindingSize);
          else assert.ok(r.size<=limits.maxStorageBufferBindingSize);
        }
        if(texture) assert.equal(texture.sampleType==='depth',r.texture.format==='depth32float');
        if(sampler) assert.equal(sampler.type==='comparison',r.compare==='less-equal');
      }
      calls.bindings.push(desc);
      return desc;
    },
    createSampler(desc) { calls.samplers.push(desc); return desc; },
    createBuffer(desc) {
      assert.ok(desc.size<=limits.maxBufferSize && desc.size%4===0);
      const buffer={...desc,destroy:()=>{buffer.retired=true}};
      return buffer;
    },
    createTexture:makeTexture,
    queue:recordQueue(calls,options),
    createCommandEncoder() {
      return {
        beginRenderPass:info=>beginPass(calls,info),beginComputePass:info=>beginPass(calls,info),
        clearBuffer(buffer,offset,size) { calls.clears.push([buffer,offset,size]); },
        copyTextureToTexture({texture:src,mipLevel:a=0},{texture:dst,mipLevel:b=0},size) {
          assert.ok(src.usage&GPUTextureUsage.COPY_SRC);
          assert.ok(dst.usage&GPUTextureUsage.COPY_DST);
          assert.equal(src.format,dst.format);
          const block=/^(astc|bc7)/.test(src.format)?4:1;
          assert.deepEqual(src.size.map(n=>Math.max(block,n>>a)),size);
          if(dst.size) assert.deepEqual(dst.size.map(n=>Math.max(block,n>>b)),size);
          assert.ok(!src.retired && !dst.retired);
          calls.copies.push([src.label,dst.label]);
        },
        finish:()=>'commands'
      };
    }
  };
}

export function gpuHost(options={}) {
  globalThis.GPUShaderStage={VERTEX:1,FRAGMENT:2,COMPUTE:4};
  globalThis.GPUBufferUsage={COPY_DST:8,INDEX:16,VERTEX:32,UNIFORM:64,STORAGE:128,INDIRECT:256};
  globalThis.GPUTextureUsage={COPY_SRC:1,COPY_DST:2,TEXTURE_BINDING:4,RENDER_ATTACHMENT:16};
  const calls={urls:[],modules:[],stages:[],writes:[],uploads:[],samplers:[],bindings:[],textures:[],submit:0,passes:[],
    copies:[],attachments:[],images:[],clears:[],dispatches:[],draws:[],destroyed:0,configured:0,requests:0};
  const lost=Promise.withResolvers(), listeners={};
  const limits={
    maxBindGroups:4,maxTextureDimension2D:8192,maxStorageBuffersPerShaderStage:8,
    maxComputeInvocationsPerWorkgroup:256,maxComputeWorkgroupSizeX:256,
    maxUniformBufferBindingSize:65536,maxStorageBufferBindingSize:134217728,maxBufferSize:268435456,
    minUniformBufferOffsetAlignment:256,minStorageBufferOffsetAlignment:256,...options.limits
  };
  const device=mockDevice(limits,calls,lost,listeners,options);
  const context={
    configure({usage,alphaMode,format,viewFormats=[]}) {
      assert.equal(alphaMode,'opaque');
      assert.ok(usage&GPUTextureUsage.COPY_DST);
      calls.configured++;
      this.current={label:'Canvas',usage,format,createView(desc) {
        assert.ok(viewFormats.includes(desc.format));
        return {...desc,texture:this};
      }};
    },
    getCurrentTexture() { return this.current; },
    unconfigure() { this.current=null; }
  };
  const surface={
    setAttribute(){},getContext:type=>type==='webgpu' && !options.noContext?context:null,
    remove(){this.attached=false}
  };
  const canvas={
    ownerDocument:{createElement:name=>{assert.equal(name,'canvas');return surface}},
    before(node){assert.equal(node,surface);assert.ok(calls.submit);surface.attached=true}
  };
  const adapter={limits,features:device.features,info:{isFallbackAdapter:!!options.software},requestDevice:async desc=>{
    calls.required=desc?.requiredFeatures;
    if(options.rejectDevice) throw Error('Device unavailable');
    return options.device??device;
  }};
  const navigator={gpu:{
    getPreferredCanvasFormat:()=>'bgra8unorm',
    async requestAdapter() {
      calls.requests++;
      return 'adapter' in options?options.adapter:adapter;
    }
  }};
  async function load(url) {
    calls.urls.push(url);
    const file=url.split('?')[0].replace('/assets/textures/','/assets/runtime/textures/');
    return {ok:!url.includes(options.missing??'!'),status:404,
      arrayBuffer:()=>readFile(new URL('../../..'+file,import.meta.url)),
      text:()=>readFile(new URL('../../..'+file,import.meta.url),'utf8')};
  }
  const supported=actual=>[3,2048,4,64,64,480,393216,393216].every((n,i)=>actual[i]>=n);
  const badge={};
  return {boot:{navigator,canvas,badge,load,supported},badge,surface,calls,device,lost,listeners};
}

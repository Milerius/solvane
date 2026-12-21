import assert from 'node:assert/strict';

// Check the actual offscreen draw and pixel-transfer lifecycle without a browser.
export function paperdollFixture(game,hud,get) {
  const calls=[], samples=[], timers=new Map(), live=new Set();
  const surface=get('item-view'), source=get('world-canvas'), w=surface.width=448;
  let timer=0, signal=true, time=0, bound=null;
  const gl={drawingBufferWidth:1440,drawingBufferHeight:900};
  for(const name of ['FRAMEBUFFER_COMPLETE','FRAMEBUFFER','RENDERBUFFER','DEPTH_COMPONENT24','RGBA8','COLOR_ATTACHMENT0',
    'DEPTH_ATTACHMENT','PIXEL_PACK_BUFFER','STREAM_READ','COLOR','DEPTH','DEPTH_TEST','RGBA','UNSIGNED_BYTE',
    'CULL_FACE','SYNC_GPU_COMMANDS_COMPLETE','TIMEOUT_EXPIRED','WAIT_FAILED','CONDITION_SATISFIED']) gl[name]=name;
  for(const fn of ['bindBuffer','bindRenderbuffer','bindVertexArray','viewport','disable','renderbufferStorage',
    'framebufferRenderbuffer','bufferData','readPixels','clearBufferfv','enable','flush','getBufferSubData']) {
    gl[fn]=(...args)=>calls.push([fn,...args]);
  }
  for(const kind of ['Framebuffer','Renderbuffer','Buffer','Sync']) {
    gl['create'+kind]=()=>{const handle={kind};live.add(handle);return handle};
    gl['delete'+kind]=handle=>assert.ok(live.delete(handle));
  }
  gl.fenceSync=gl.createSync;
  gl.clientWaitSync=(_,flags,timeout)=>{
    assert.deepEqual([flags,timeout],[0,0]);
    return signal?gl.CONDITION_SATISFIED:gl.TIMEOUT_EXPIRED;
  };
  gl.bindFramebuffer=(_,handle)=>{bound=handle};
  gl.checkFramebufferStatus=()=>gl.FRAMEBUFFER_COMPLETE;
  const ctx={createImageData:(width,height)=>({data:new Uint8ClampedArray(width*height*4)}),
    putImageData:()=>calls.push(['display'])};
  source.getContext=type=>{assert.equal(type,'webgl2');return gl};
  surface.getContext=type=>{assert.equal(type,'2d');return ctx};
  game.draw_portrait=(gear,yaw,time)=>{
    assert.equal(bound?.kind,'Framebuffer');
    samples.push({gear:[...gear],yaw,time});
  };
  game.preview_equipment=()=>assert.fail('Floating window used the world camera');
  game.cancel=()=>assert.fail('Floating window cancelled world controls');
  globalThis.setTimeout=(fn,ms)=>{timers.set(++timer,{fn,ms});return timer};
  globalThis.clearTimeout=id=>timers.delete(id);
  function frame() {
    hud.preview.frame(time+=40);
    assert.equal(bound,null);
    return samples.at(-1)?.gear;
  }
  function leave() {
    for(const [id,t] of timers) if(t.ms<=200) {
      timers.delete(id);
      t.fn();
    }
    return frame();
  }
  return {gl,frame,leave,calls,samples,live,setReady:on=>{signal=on},bound:()=>bound,w};
}

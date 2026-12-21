import { get, fighting } from '../state.js?v=30';

// Render between world frames into a private color/depth target. Fence the
// transfer, then pick up only completed pixels on a later animation frame.
// The game's next pass expects the default framebuffer, full viewport,
// texture unit 0, depth writes enabled and blending and culling disabled.
function surface(gl,canvas) {
  const size=canvas.width, ctx=canvas.getContext('2d');
  const pixels=ctx.createImageData(size,size);
  const buffer=gl.createBuffer(), fbo=gl.createFramebuffer();
  const color=gl.createRenderbuffer(), depth=gl.createRenderbuffer();
  let fence, submitted;
  function reset() {
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER,null);
    gl.bindRenderbuffer(gl.RENDERBUFFER,null);
    gl.bindFramebuffer(gl.FRAMEBUFFER,null);
    gl.bindVertexArray(null);
    gl.viewport(0,0,gl.drawingBufferWidth,gl.drawingBufferHeight);
    gl.disable(gl.CULL_FACE);
  }
  function dispose() {
    if(fence) gl.deleteSync(fence);
    gl.deleteBuffer(buffer);
    gl.deleteFramebuffer(fbo);
    gl.deleteRenderbuffer(depth);
    gl.deleteRenderbuffer(color);
  }
  function attach(rb,type,attachment) {
    gl.bindRenderbuffer(gl.RENDERBUFFER,rb);
    gl.renderbufferStorage(gl.RENDERBUFFER,type,size,size);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER,attachment,gl.RENDERBUFFER,rb);
  }
  try {
    if(!fbo || !color || !depth || !buffer) throw Error('Paperdoll target unavailable');
    gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
    attach(color,gl.RGBA8,gl.COLOR_ATTACHMENT0);
    attach(depth,gl.DEPTH_COMPONENT24,gl.DEPTH_ATTACHMENT);
    if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE) throw Error('Incomplete paperdoll target');
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER,buffer);
    gl.bufferData(gl.PIXEL_PACK_BUFFER,pixels.data.byteLength,gl.STREAM_READ);
  } catch(error) {
    dispose();
    throw error;
  } finally { reset(); }
  function receive(revision) {
    if(!fence) return true;
    const ready=gl.clientWaitSync(fence,0,0);
    if(ready===gl.TIMEOUT_EXPIRED) return false;
    gl.deleteSync(fence);
    fence=null;
    if(ready===gl.WAIT_FAILED) throw Error('Paperdoll transfer failed');
    if(revision!==submitted) return true;
    try {
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER,buffer);
      gl.getBufferSubData(gl.PIXEL_PACK_BUFFER,0,pixels.data);
    } finally { gl.bindBuffer(gl.PIXEL_PACK_BUFFER,null); }
    ctx.putImageData(pixels,0,0);
    canvas.hidden=false;
    return true;
  }
  function submit(revision,draw) {
    try {
      gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
      gl.viewport(0,0,size,size);
      gl.clearBufferfv(gl.COLOR,0,[0,0,0,0]);
      gl.clearBufferfv(gl.DEPTH,0,[1]);
      gl.enable(gl.DEPTH_TEST);
      draw();
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER,buffer);
      gl.readPixels(0,0,size,size,gl.RGBA,gl.UNSIGNED_BYTE,0);
      fence=gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE,0);
      if(!fence) throw Error('Paperdoll fence unavailable');
      submitted=revision;
      gl.flush();
    } finally { reset(); }
  }
  return {submit,receive,dispose};
}

export function turntable(game) {
  const canvas=get('item-view'), sheet=get('char-modal');
  let gear, yaw=0, back=false, last=0, next=0, revision=0, gpu, failed=false, drag;
  canvas.onpointerdown=e=>{
    if(e.button!==0) return;
    canvas.setPointerCapture(e.pointerId);
    drag={id:e.pointerId,x:e.clientX};
    e.preventDefault();
  };
  canvas.onpointermove=e=>{
    if(drag?.id!==e.pointerId) return;
    yaw+=(e.clientX-drag.x)*.019;
    drag.x=e.clientX;
    next=0;
  };
  canvas.onlostpointercapture=()=>{drag=undefined};
  canvas.onkeydown=e=>{
    if(!['ArrowLeft','ArrowRight'].includes(e.key)) return;
    yaw+=e.key==='ArrowRight'?.2:-.2;
    e.preventDefault();
    e.stopPropagation();
    next=0;
  };
  function show(view,rear,name) {
    canvas.setAttribute('aria-label',name+' · Drag or use arrows to rotate');
    if(gear && gear.every((n,i)=>n===view[i]) && rear===back) return;
    if(rear!==back) yaw=rear?Math.PI:0;
    back=rear;
    gear=view;
    revision++;
    next=0;
  }
  function clear() {
    gpu?.dispose();
    gpu=gear=drag=undefined;
    last=next=yaw=0;
    canvas.hidden=true;
    back=failed=false;
  }
  function frame(time) {
    if(!gear || failed) return;
    if(!sheet.open || sheet.hidden || sheet.dataset.shaded==='true' || fighting() || document.body.classList.contains('fitting')) return clear();
    try {
      gpu ??=surface(get('world-canvas').getContext('webgl2'),canvas);
      if(!gpu.receive(revision) || time<next) return;
      const reduced=globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
      if(last && !reduced && !drag && !canvas.matches(':hover,:focus') && !back) {
        yaw+=Math.min(100,time-last)*.00033;
      }
      last=time;
      next=time+(reduced?200:1000/30);
      gpu.submit(revision,()=>game.draw_portrait(gear,yaw,reduced?0:time/1000));
    } catch(error) {
      clear();
      failed=true;
      throw error;
    }
  }
  return {show,clear,frame};
}

// FrameView::spells lends two vec4s per instance. The fixed prefix is
// independent of model, bone, weather and Cinema pollen storage.
const capacity=64, stride=32;
export const spellInputs=[{
  arrayStride:stride,stepMode:'instance',
  attributes:[0,1].map(shaderLocation=>({shaderLocation,offset:16*shaderLocation,format:'float32x4'}))
}];

// Submit only the longest occupied prefix in this batch. The last 56 quads
// are reserved for the barrier and seven before that finish the hit shower.
function quads(tag) {
  const kind=tag&15;
  if((tag&4096) || kind===9) return 1;
  if(kind===14) return 9;
  if(kind===3 || (tag&256)) return 128;
  if((tag&128) || kind===2 || kind===7 || (tag>>9)>=2) return 72;
  return 65;
}

export function spellBatch(device) {
  let buffer, count=0, vertices=0;
  function upload(rows) {
    count=0;
    if(rows===undefined) return;
    if(!(rows instanceof Float32Array) || rows.byteLength%stride || rows.byteLength>capacity*stride)
      throw Error('Invalid spell layout');
    if(!rows.length) return;
    const calm=rows[7]&4096;
    let parts=0;
    for(let i=0;i<rows.length;i+=8) {
      for(let j=i;j<i+8;j++) if(!Number.isFinite(rows[j])) throw Error('Invalid spell value');
      const age=rows[i+3], tag=rows[i+7];
      if(age<0 || age>1 || !Number.isInteger(tag) || tag<0 || tag>=8192 ||
         (tag&4096)!==calm || (tag&15)>14 || ((tag>>4)&7)>4)
        throw Error('Invalid spell tag or phase');
      parts=Math.max(parts,quads(tag));
    }
    buffer??=device.createBuffer({label:'Spell contacts',size:capacity*stride,
      usage:GPUBufferUsage.VERTEX|GPUBufferUsage.COPY_DST});
    device.queue.writeBuffer(buffer,0,rows);
    count=rows.byteLength/stride;
    vertices=6*parts;
  }
  function draw(pass) {
    pass.setVertexBuffer(0,buffer,0,count*stride);
    pass.draw(vertices,count);
  }
  function dispose() {
    count=0;
    buffer?.destroy();
    buffer=null;
  }
  return {upload,draw,dispose,get count(){return count}};
}

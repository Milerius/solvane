import { requirePbr } from './pbr_manifest.js?v=32';

// Some WebGL2 hosts can decode WebP but have no ImageDecoder in a Worker.
// A 2D canvas associates alpha, which loses detail in transparent data texels.
// Copy through a temporary, unfiltered RGBA8 attachment on the worker instead.
let reader;

function context() {
  if(!reader || reader.isContextLost()) {
    reader=new OffscreenCanvas(1,1).getContext('webgl2',{antialias:false,depth:false});
    requirePbr(reader,'worker RGBA readback');
    reader.pixelStorei(reader.UNPACK_COLORSPACE_CONVERSION_WEBGL,reader.NONE);
    reader.pixelStorei(reader.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);
  }
  return reader;
}

export async function bitmapStripes(bytes,size,consume) {
  const blob=new Blob([bytes],{type:'image/webp'});
  const bitmap=await createImageBitmap(blob,{premultiplyAlpha:'none',colorSpaceConversion:'none'});
  let gl,texture,target;
  try {
    requirePbr(bitmap.width===size && bitmap.height===size,'WebP dimensions');
    gl=context();
    texture=gl.createTexture();
    target=gl.createFramebuffer();
    requirePbr(texture && target,'worker RGBA allocation');
    gl.bindTexture(gl.TEXTURE_2D,texture);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,gl.RGBA,gl.UNSIGNED_BYTE,bitmap);
    gl.bindFramebuffer(gl.FRAMEBUFFER,target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,texture,0);
    requirePbr(gl.checkFramebufferStatus(gl.FRAMEBUFFER)===gl.FRAMEBUFFER_COMPLETE,'worker RGBA texture');
    const height=Math.min(64,size);
    const pixels=new Uint8Array(4*size*height);
    for(let y=0;y<size;y+=height) {
      gl.readPixels(0,y,size,height,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
      requirePbr(gl.getError()===gl.NO_ERROR && !gl.isContextLost(),'worker RGBA transfer');
      consume(pixels,y*size*4);
    }
  } finally {
    bitmap.close();
    if(target) gl.deleteFramebuffer(target);
    if(texture) gl.deleteTexture(texture);
  }
}

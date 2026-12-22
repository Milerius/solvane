import { depth, hdr, hiZ, wet } from './cinema_pipelines.js?v=32';
import { mib, verifyBytes } from './pbr_manifest.js?v=32';

const lutHash='27b55893d1d63fbf3e8ed06fe40b62bae541310d3f115d38a68069dde8a88108';
export async function fetchAgx(load,signal) {
  const response=await load('/assets/textures/agx_medium_high.rgba16f?v='+lutHash,{signal});
  if(!response.ok) throw Error('AgX HTTP '+response.status);
  const bytes=new Uint8Array(await response.arrayBuffer());
  if(bytes.length!==33**3*8) throw Error('Incomplete AgX LUT');
  return verifyBytes(bytes,lutHash);
}

export class TexturePool {
  objects=[];
  bytes=0;
  constructor(device) { this.device=device; }
  add(label,size,format,mipLevelCount=1,extra={}) {
    const {RENDER_ATTACHMENT,TEXTURE_BINDING}=GPUTextureUsage;
    const texture=this.device.createTexture({
      label,size,format,mipLevelCount,usage:RENDER_ATTACHMENT|TEXTURE_BINDING,...extra
    });
    this.objects.push(texture);
    const bytes=(format===hdr?8:4)*(size[2]??1);
    for(let i=0;i<mipLevelCount;i++) this.bytes+=bytes*Math.max(1,size[0]>>i)*Math.max(1,size[1]>>i);
    return texture;
  }
  chain(label,size,format,count) {
    const texture=this.add(label,size,format,count);
    const levels=Array.from({length:count},(_,baseMipLevel)=>texture.createView({baseMipLevel,mipLevelCount:1}));
    return {levels,view:texture.createView()};
  }
  dispose() {
    this.objects.forEach(t=>t.destroy());
    this.objects.length=0;
    this.bytes=0;
  }
}

export function lighting(pool,cinema,resolution,lut) {
  const {device}=pool;
  const count=cinema?3:2;
  const array=pool.add('Cascaded sun',[resolution,resolution,count],depth);
  const shadows=array.createView({dimension:'2d-array'});
  const layers=Array.from({length:count},(_,baseArrayLayer)=>array.createView({
    dimension:'2d',baseArrayLayer,arrayLayerCount:1
  }));
  const usage=GPUTextureUsage.COPY_DST|GPUTextureUsage.TEXTURE_BINDING;
  const table=pool.add('AgX Medium High',[33,33,33],hdr,1,{dimension:'3d',usage});
  device.queue.writeTexture({texture:table},lut,{bytesPerRow:33*8,rowsPerImage:33},[33,33,33]);
  const transmit=pool.add('Transmittance',[256,64],hdr).createView();
  const scatter=pool.add('Multiple scattering',[32,32],hdr).createView();
  const sky=pool.add('Sky view',[192,108],hdr).createView();
  const sampler=device.createSampler({minFilter:'linear',magFilter:'linear',mipmapFilter:'linear'});
  return {shadows,layers,transmit,scatter,sky,sampler,agx:table.createView()};
}

export function targets(pool,size,cinema,resolution) {
  const half=size.map(n=>Math.ceil(n/2));
  const count=Math.min(cinema?5:3,1+Math.floor(Math.log2(Math.max(...half))));
  const h0=pool.add('H0 opaque radiance',size,hdr).createView();
  const h1=pool.add('H1 composited radiance',size,hdr).createView();
  const eye=pool.add('Reverse eye depth',size,depth).createView();
  const surface=pool.add('Normal, roughness, pool',size,wet).createView();
  const full=pool.bytes;
  const pyramid=pool.chain('Reverse Hi-Z',half,hiZ,count);
  const ao=pool.add('Horizon and contact',half,wet).createView();
  // Clouds expire at sky composition, SSR and shafts at H1. Reuse both
  // half-size targets for the first levels of the two Kawase pyramids.
  const down=pool.chain('Clouds / reflections / bloom down',half,hdr,count).levels;
  const up=pool.chain('Shafts / bloom up',half,hdr,Math.max(1,count-1)).levels;
  const near=cinema?pool.add('Near bokeh',half,hdr).createView():ao;
  const far=cinema?pool.add('Far bokeh',half,hdr).createView():ao;
  const scratch=pool.bytes-full;
  const budget=448*mib-16*mib-resolution**2*4*(cinema?3:2)-pool.bytes;
  if(scratch>96*mib || budget<0) throw Error('Cinema allocation limit');
  return {h0,h1,eye,surface,pyramid,ao,down,up,near,far,half,size,scratch,budget};
}

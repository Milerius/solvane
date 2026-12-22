import { depth, hdr, wet } from './cinema_pipelines.js?v=32';

// Draw objects and visibility batches are mutated in place. Snapshot only
// command operands, including the actual group and indirect argument buffer.
// Camera, poses, dyes, transforms and culling results stay live in GPU buffers.
function unchanged(rows,draws,owner,suffix,layer) {
  let same=rows.length===draws.length;
  rows.length=draws.length;
  for(let i=0;i<draws.length;i++) {
    const row=rows[i]??={};
    const {mesh,indices,first,start,count,family,batch}=draws[i];
    const kind=mesh.cloak && !suffix?'cloak':mesh.kind;
    const visibility=layer<0?batch:null;
    const args=visibility?.args.buffer;
    const storage=owner.data.group(owner.programs[kind+suffix].groups[2],visibility);
    if(row.mesh===mesh && row.indices===indices && row.first===first &&
       row.start===start && row.count===count && row.family===family &&
       row.args===args && row.storage===storage) continue;
    same=false;
    row.mesh=mesh;
    row.indices=indices;
    row.first=first;
    row.start=start;
    row.count=count;
    row.family=family;
    row.args=args;
    row.storage=storage;
  }
  return same;
}

// Each of the three uniform offsets has separate depth, opaque and shadow
// commands. Record only after seeing the same list twice at that offset.
export class CinemaBundles {
  rings=new Map();
  clear() { this.rings.clear(); }
  draw(owner,pass,draws,suffix='',layer=-1,distant=false) {
    const {device,data}=owner;
    if(draws.length<16 || !device.createRenderBundleEncoder || !pass.executeBundles) {
      return owner.indexed(pass,draws,suffix,undefined,layer);
    }
    const ring=data.frame.current;
    let sets=this.rings.get(ring);
    if(!sets) this.rings.set(ring,sets=[]);
    const key=layer<0?Number(!!suffix):2+2*layer+Number(distant);
    const entry=sets[key]??={rows:[]};
    if(!unchanged(entry.rows,draws,owner,suffix,layer)) {
      entry.commands=null;
      return owner.indexed(pass,draws,suffix,undefined,layer);
    }
    if(!entry.commands) {
      const encoder=device.createRenderBundleEncoder({
        label:'Cinema '+key,depthStencilFormat:depth,colorFormats:suffix?[]:[hdr,wet]
      });
      owner.indexed(encoder,draws,suffix,undefined,layer);
      entry.commands=[encoder.finish()];
    }
    pass.executeBundles(entry.commands);
  }
}

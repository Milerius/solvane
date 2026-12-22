import { bind } from './pipelines.js?v=32';
import { cameraBytes } from './cinema_camera.js?v=32';
import { demand, family, palette } from './world_materials.js?v=32';

const maxGrass=65536;
export const pollenCount=512;
const scale=(n,lo,hi)=>Math.max(lo,Math.min(hi,n));

function nearDistance(mesh,models,n,start,f,project) {
  const {min,max}=mesh;
  if(!min || !max) return 1/f[39];
  // World-space distance to the closest point of a transformed box.
  let distance=0;
  let x=f[12],y=f[13],w=f[15],rx=0,ry=0;
  for(let axis=0;axis<3;axis++) {
    const row=4*start+axis;
    let lo=models[12*n+row],hi=lo;
    for(let i=0;i<3;i++) {
      const component=models[4*n*i+row];
      lo+=component*(component<0?max[i]:min[i]);
      hi+=component*(component<0?min[i]:max[i]);
    }
    const p=f[32+axis];
    distance+=(p-scale(p,lo,hi))**2;
    if(project) {
      // Conservative clip bounds with room for wind and animated limbs.
      // Off-camera actors must not displace the building in front of us.
      const mid=(lo+hi)*.5,r=(hi-lo)*.5+.5,k=4*axis;
      x+=mid*f[k];
      y+=mid*f[k+1];
      rx+=r*Math.abs(f[k]);
      ry+=r*Math.abs(f[k+1]);
      w+=mid*f[k+3]+r*Math.abs(f[k+3]);
    }
  }
  if(project && (w<=0 || Math.abs(x)>w+rx || Math.abs(y)>w+ry)) return Infinity;
  return Math.sqrt(distance);
}

export function projectedRepeats(list,models,n,f,camera,density=new Float32Array(12)) {
  const focal=camera.words[138]*camera.words[113]/camera.words[109];
  const floor=Math.max(.22*camera.words[121],.35);
  const perspective=!!(f[3] || f[7] || f[11]);
  for(const draw of list) {
    const {mesh,mode,start,count=1}=draw;
    const category=draw.family=family(mesh,mode);
    if(!category) continue;
    // Sampled batches may have an in-view member between two probes.
    const project=perspective && count<=32;
    let distance=nearDistance(mesh,models,n,start,f,project);
    // Sample at most 32 bounds per batch. Dense grasses share the same
    // veined sheet as nearby trees and never need a second full CPU walk.
    const step=Math.ceil(count/32);
    for(let i=step;i<count && distance>floor;i+=step)
      distance=Math.min(distance,nearDistance(mesh,models,n,start+i,f,project));
    demand(density,category,focal/Math.max(distance,floor));
  }
  return density;
}

export class CinemaScene {
  allocated=[];
  contacts=new Float32Array(32*8);
  clumps=new Uint32Array(2*maxGrass);
  lengths=new Float32Array(this.clumps.buffer);
  shadowWords=new Float32Array(120);
  viewGroups=new Map();
  constructor(device,data,camera) {
    this.device=device;
    this.data=data;
    this.camera=camera;
    const buffer=(label,size,usage=GPUBufferUsage.STORAGE)=>{
      const result=device.createBuffer({label,size,usage:usage|GPUBufferUsage.COPY_DST});
      this.allocated.push(result);
      return {buffer:result,offset:0,size};
    };
    this.view=buffer('Cinema view',cameraBytes,GPUBufferUsage.UNIFORM);
    this.families=palette.map((_,id)=>{
      const item=buffer('Surface family '+id,16,GPUBufferUsage.UNIFORM);
      device.queue.writeBuffer(item.buffer,0,new Uint32Array([id,0,0,0]));
      return item;
    });
    this.layers=Array.from({length:camera.count},(_,i)=>buffer('CSM '+i,480,GPUBufferUsage.UNIFORM));
    this.dust=buffer('Pollen',pollenCount*48);
    this.feet=buffer('Contacts',this.contacts.byteLength);
    this.grass=buffer('Clumps',this.clumps.byteLength);
    data.extra([this.feet,buffer('Bend',16*maxGrass),this.dust,buffer('Roots',4*maxGrass),this.grass]);
  }

  updateContacts(feet,models,n,opaque,f) {
    const [x,y,z,speed]=feet, dt=Math.max(.001,f[109]);
    const vx=scale((x-(this.x??x))/dt,-5,5),vz=scale((z-(this.z??z))/dt,-5,5);
    this.x=x; this.z=z;
    const k=.093/Math.max(.5,Math.hypot(vx,vz));
    const dx=Math.abs(vz)+Math.abs(vx)<.05 ? .09 : -vz*k;
    this.contacts.fill(0);
    for(const i of [0,1]) {
      const side=2*i-1;
      this.contacts.set([x+side*dx,y,z+side*vx*k,.38,vx,vz,.17+.018*Math.min(5,speed),0],8*i);
    }
    let count=2;
    for(const {mesh,start} of opaque) {
      if(!mesh.mount || count>28) continue;
      const p=12*n+start*4;
      for(const u of [-.22,.22]) for(const v of [-.57,.57]) {
        const axis=i=>models[p+i]+u*models[4*start+i]+v*models[8*n+4*start+i];
        this.contacts.set([axis(0),axis(1),axis(2),.56,0,0,.26,0],count++*8);
      }
    }
    this.device.queue.writeBuffer(this.feet.buffer,0,this.contacts);
  }

  blades(opaque,models,n,f) {
    const length=Math.min(n,maxGrass);
    this.clumps.fill(0,0,2*length);
    let count=0;
    for(const {mesh,start,mode,count:instances} of opaque) {
      if(!mesh.clump && !(mesh.kind==='hero' && (mode===12 || mode===15))) continue;
      for(let id=start;id<Math.min(length,start+instances);id++) {
        const p=12*n+id*4;
        const d2=(models[p]-f[32])**2+(models[p+1]-f[33])**2+(models[p+2]-f[34])**2;
        if(d2>=1024 || this.clumps[2*id+1]) continue;
        this.clumps[count++*2]=id;
        this.lengths[id*2+1]=mesh.max?.[1]??.46;
      }
    }
    if(length) this.device.queue.writeBuffer(this.grass.buffer,0,this.clumps,0,length*2);
    return count;
  }

  prepare(f,feet,models,surfaces,n,lists,options) {
    for(const d of lists.opaque) d.mode=surfaces[40*d.start+6];
    for(const d of lists.crowns) d.mode=surfaces[40*d.start+6];
    const isle=lists.cascades.some(d=>d.mesh.id===15);
    const {camera}=this;
    const state=camera.prepare(f,{...options,isle,casters:lists.casters.length});
    const blades=this.blades(lists.opaque,models,n,f);
    camera.words[159]=blades;
    this.updateContacts(feet,models,n,lists.opaque,f);
    this.device.queue.writeBuffer(this.view.buffer,0,camera.words);
    this.shadowWords.set(f);
    for(const i of state.update) {
      this.shadowWords.set(camera.layers[i].vp,16);
      this.device.queue.writeBuffer(this.layers[i].buffer,0,this.shadowWords);
    }
    const density=projectedRepeats(lists.opaque,models,n,f,camera);
    projectedRepeats(lists.crowns,models,n,f,camera,density);
    return {...state,blades,density,pollen:f[109]>0 && f[47]<.5 && f[51]===0};
  }

  group(layout,layer=-1) {
    const ring=this.data.frame.current;
    let slots=this.viewGroups.get(ring);
    if(!slots) this.viewGroups.set(ring,slots=[]);
    return slots[layer+1]??=bind(this.device,layout,[this.layers[layer]??ring[0],ring[1],this.view]);
  }
  particles(layout) {
    return this.particleGroup??=bind(this.device,layout,{3:this.dust});
  }
  dispose() {
    this.data.extra();
    this.allocated.forEach(buffer=>buffer.destroy());
  }
}

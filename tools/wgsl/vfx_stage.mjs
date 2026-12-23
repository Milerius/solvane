// A small, reproducible combat stage for offscreen measurements. Everything
// goes through the shipped mesh, shadow and lighting passes, including the
// chamfered one metre tiles. The actor uses its first authored idle sample.
import { readFileSync } from 'node:fs';
import { solar } from '../../crates/client-web/static/js/gpu/cinema_camera.js';

const identity=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];
const normalize=v=>v.map(x=>x/Math.hypot(...v));
const cross=([x,y,z],[a,b,c])=>[y*c-z*b,z*a-x*c,x*b-y*a];
const dot=(a,b)=>a.reduce((s,n,i)=>s+n*b[i],0);
const shift=(a,b,s=1)=>a.map((n,i)=>n+s*b[i]);
const times=(a,b)=>Array.from({length:16},(_,i)=>
  [0,1,2,3].reduce((s,j)=>s+a[j*4+i%4]*b[(i&12)+j],0));
const transpose=rows=>Array.from({length:16},(_,i)=>rows[i%4][i>>2]);

function camera(yaw,pitch,distance,target,span,shadow=false) {
  const aim=[Math.sin(yaw)*Math.cos(pitch),Math.sin(pitch),Math.cos(yaw)*Math.cos(pitch)];
  const eye=shift(target,aim,distance);
  const x=normalize(cross([0,1,0],aim)),y=cross(aim,x);
  const row=(axis,scale)=>[...axis.map(n=>n*scale),-dot(axis,eye)*scale];
  const sx=shadow?1:9/16, size=(shadow?1:distance)*2/span;
  const z=row(aim,shadow?-1/40:-80/79.9);
  z[3]-=shadow?0:8/79.9;
  return {eye,aim,matrix:transpose([row(x,sx*size),row(y,size),z,shadow?[0,0,0,1]:row(aim,-1)])};
}

function palette(glb,view) {
  const {nodes,animations,skins,accessors}=glb;
  const floating=id=>new Float32Array(view(accessors[id].bufferView).buffer,
    view(accessors[id].bufferView).byteOffset+(accessors[id].byteOffset??0),view(accessors[id].bufferView).length/4);
  const {channels,samplers}=animations.find(x=>x.name==='Idle');
  for(const {target,sampler} of channels) {
    nodes[target.node][target.path]=floating(samplers[sampler].output).slice(0,target.path==='rotation'?4:3);
  }
  const {joints,inverseBindMatrices}=skins[0],bind=floating(inverseBindMatrices);
  function world(id) {
    const {translation=[0,0,0],rotation=[0,0,0,1]}=nodes[id];
    const [x,y,z,w]=rotation;
    const local=[
      1-2*(y*y+z*z),2*(x*y+z*w),2*(x*z-y*w),0,
      2*(x*y-z*w),1-2*(x*x+z*z),2*(y*z+x*w),0,
      2*(x*z+y*w),2*(y*z-x*w),1-2*(x*x+y*y),0,
      ...translation,1
    ];
    const parent=nodes.findIndex(n=>n.children?.includes(id));
    return parent<0?local:times(world(parent),local);
  }
  const poses=joints.map((id,i)=>times(world(id),bind.subarray(i*16,i*16+16)));
  return Float32Array.from(Array.from({length:32},(_,i)=>poses[i]??identity).flat());
}

function board() {
  const points=[],normals=[],colors=[],indices=[];
  function face(p,normal,color) {
    const i=points.length/3;
    for(const v of p) {
      points.push(...v);
      normals.push(...normal);
      colors.push(...color,255);
    }
    indices.push(i,i+1,i+2,i,i+2,i+3);
  }
  const top=[0,1,0];
  const quad=(x,y,z,r)=>[[x-r,y,z-r],[x-r,y,z+r],[x+r,y,z+r],[x+r,y,z-r]];
  face(quad(0,-.055,0,18),top,[6,11,19]);
  for(let x=-11;x<=11;x++) for(let z=-11;z<=11;z++) {
    const shade=(x*31+z*13+382)%7;
    const level=(x+z)&1;
    const inner=quad(x,0,z,.47),outer=quad(x,-.036,z,.493);
    const field=level?[6+shade,13+shade,26+shade]:[3+shade,9+shade,19+shade];
    face(inner,top,field);
    for(let i=0;i<4;i++) {
      const j=(i+1)%4;
      const normal=normalize([outer[i][0]+outer[j][0]-2*x,.58,outer[i][2]+outer[j][2]-2*z]);
      face([inner[i],outer[i],outer[j],inner[j]],normal,[19,35,45]);
      // Four small corner inlays leave a clear band to inspect spill and depth.
      const ax=i<2?-1:1, az=(i===1 || i===2)?1:-1;
      const lo=x+.4*ax,hi=z+.4*az;
      const metal=(x===0 && z===0)?[187,115,41]:[47,60,67];
      const rect=(a,b,w,h)=>[[a-w,.001,b-h],[a-w,.001,b+h],[a+w,.001,b+h],[a+w,.001,b-h]];
      face(rect(lo-.046*ax,hi,.056,.008),top,metal);
      face(rect(lo,hi-.048*az,.008,.05),top,metal);
    }
  }
  const buffers=[new Float32Array(points),new Float32Array(normals),new Uint8Array(colors),new Uint16Array(indices)];
  let byteLength=0;
  const bufferViews=buffers.map(b=>{
    const v={byteOffset:byteLength,byteLength:b.byteLength};
    byteLength+=b.byteLength;
    return v;
  });
  const accessors=buffers.map((b,i)=>({bufferView:i,count:b.length/[3,3,4,1][i],
    componentType:[5126,5126,5121,5123][i],type:['VEC3','VEC3','VEC4','SCALAR'][i]}));
  Object.assign(accessors[0],{min:[-18,-.055,-18],max:[18,0,18]});
  accessors[2].normalized=true;
  const attributes={POSITION:0,NORMAL:1,COLOR_0:2};
  const meshes=[{name:'Slate',primitives:[{attributes,indices:3}]}];
  const json=JSON.stringify({asset:{version:'2.0'},buffers:[{byteLength}],bufferViews,accessors,meshes});
  const header=Buffer.from(json.padEnd((json.length+3)&~3));
  const words=array=>Buffer.from(new Uint32Array(array).buffer);
  const bytes=Buffer.concat([words([0x46546c67,2,28+header.length+byteLength,header.length,0x4e4f534a]),
    header,words([byteLength,0x004e4942]),...buffers.map(b=>Buffer.from(b.buffer))]);
  return {bytes,count:indices.length};
}

export function stage(renderer,PNG) {
  const {bytes,count}=board();
  renderer.stage(0,bytes);
  const hero=readFileSync(new URL('../../assets/runtime/hero_aegiswarden.glb',import.meta.url));
  const length=hero.readUInt32LE(12);
  const glb=JSON.parse(hero.subarray(20,20+length));
  const view=id=>{
    const {byteOffset=0,byteLength}=glb.bufferViews[id],start=28+length+byteOffset;
    return hero.subarray(start,start+byteLength);
  };
  renderer.stage(26,hero,glb.images.map(image=>PNG.sync.read(view(image.bufferView))));
  const bones=palette(glb,view);
  const actor=glb.meshes[0].primitives;
  const n=1+actor.length;
  const surfaces=new Float32Array(n*40),transforms=new Float32Array(n*16);
  const commands=[0,0,count,0,1,3];
  function instance(i,matrix,color,roughness,metal,mode,skin) {
    for(let c=0;c<4;c++) transforms.set(matrix.slice(4*c,4*c+4),4*(c*n+i));
    surfaces.set([...color,roughness,metal,mode,0,0,0,0,0,skin],40*i);
    surfaces.fill(1,40*i+16,40*i+40);
  }
  instance(0,identity,[1,1,1,1],.81,.06,1,-1);
  const turn=.29,c=Math.cos(turn),s=Math.sin(turn);
  const model=[c,0,-s,0,0,1,0,0,s,0,c,0,0,.009,0,1];
  actor.forEach(({material,indices},i)=>{
    const m=glb.materials[material].pbrMetallicRoughness;
    commands.push((26<<16)|i,0,glb.accessors[indices].count,i+1,1,3);
    instance(i+1,model,m.baseColorFactor,m.roughnessFactor,m.metallicFactor,0,0);
  });
  return ({yaw=.53,pitch=.608,span=3.06,height=.983,actor=true}={})=>{
    const f=new Float32Array(120);
    const {eye,aim,matrix}=camera(yaw,pitch,6,[0,height,0],span);
    const day=601,light=solar(day);
    const shadow=camera(Math.atan2(light[0],light[2]),light[3],20,[0,0,0],12,true);
    f.set(matrix);
    f.set(shadow.matrix,16);
    f.set([...eye,0,...aim,1/6,day,0,0,0,1],32);
    f.set([.7,0,.7,0,...light.slice(0,3),0],108);
    return [f,new Float32Array(4),transforms,surfaces,bones,Uint32Array.from(actor?commands:commands.slice(0,6))];
  };
}

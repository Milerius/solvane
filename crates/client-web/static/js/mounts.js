import { sessionState } from './state.js?v=32';

// Row order matches the Mount enum minus one. Display copy only, the server owns
// the speeds and the stats.
export const mounts=[
  {key:'sun_strider',bonus:40,vitality:60,speed:20,mastery:10,gaits:['Idle','Trot','Gallop','Emote']},
  {key:'reef_skimmer',bonus:45,vitality:80,speed:15,mastery:15,gaits:['Idle','Trot','Glide','Emote']},
  {key:'sky_drake',bonus:55,vitality:90,speed:25,mastery:20,gaits:['Idle','Trot','Wingbeat','Emote']}
];
const PALETTE=32, SEAT=PALETTE*16, JOINTS=SEAT+16;
const riderJoints=['Spine','Chest','Neck','Head','ShoulderL','UpperArmL','ForearmL','HandL',
  'ShoulderR','UpperArmR','ForearmR','HandR','ThighL','ShinL','FootL','ThighR','ShinR','FootR'];
const widths={SCALAR:1,VEC3:3,VEC4:4,MAT4:16};
// A salute never takes the legs or wings of a moving animal.
const head=/_(Neck|Head|Jaw|Breath|Tail|Fan)$/;
let rigs=null, trial=0;
const riders=new Map();

export function previewMount(kind) { trial=kind; }

// The renderer loads three plain meshes and takes every pose from here. Keep
// the BIN chunk and its views, and drop the skeletons from the JSON alone.
export function installMounts(bytes) {
  const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
  const length=view.getUint32(12,true), start=28+length;
  const doc=JSON.parse(new TextDecoder().decode(bytes.subarray(20,20+length)));
  const read=i=>{
    const {bufferView,byteOffset=0,count,type}=doc.accessors[i], at=start+(doc.bufferViews[bufferView].byteOffset??0)+byteOffset;
    return Float32Array.from({length:count*widths[type]},(_,k)=>view.getFloat32(at+4*k,true));
  };
  const loaded=doc.skins.map((skin,i)=>rig(doc,read,skin,mounts[i]));
  if(loaded.length!==mounts.length) throw Error('Missing mounts');
  const {skins:_,animations:__,...kept}=doc;
  const roots=doc.scenes[doc.scene??0].nodes.map((id,mesh)=>({name:doc.nodes[id].name,mesh}));
  const json=new TextEncoder().encode(JSON.stringify({...kept,nodes:roots,scene:0,scenes:[{nodes:[0,1,2]}]}));
  const room=Math.ceil(json.length/4)*4, tail=bytes.subarray(20+length);
  const out=new Uint8Array(20+room+tail.length).fill(32,20,20+room), header=new DataView(out.buffer);
  [0x46546c67,2,out.length,room,0x4e4f534a].forEach((word,i)=>header.setUint32(4*i,word,true));
  out.set(json,20);
  out.set(tail,20+room);
  rigs=loaded;
  return out;
}

function rig({nodes,animations},read,skin,{key,gaits}) {
  const joints=skin.joints, inverse=read(skin.inverseBindMatrices);
  const parent=new Int32Array(joints.length).fill(-1);
  joints.forEach((id,i)=>(nodes[id].children??[]).forEach(child=>{
    const at=joints.indexOf(child);
    if(at>=0) parent[at]=i;
  }));
  const prefix=nodes[joints[0]].name.split('_')[0];
  const seat=nodes.findIndex(n=>n.name==='Socket_Rider_'+prefix);
  const anchor=joints.findIndex(id=>nodes[id].children?.includes(seat));
  if(anchor<0 || joints.length>PALETTE || parent.some((p,i)=>p>=i || (p<0 && i))) throw Error('Invalid '+key);
  const rest=new Float32Array(joints.length*10);
  joints.forEach((id,i)=>{
    const {translation=[0,0,0],rotation=[0,0,0,1],scale=[1,1,1]}=nodes[id];
    rest.set([...translation,...rotation,...scale],10*i);
  });
  const clips=gaits.map(gait=>{
    const clip=animations.find(a=>a.name===prefix+'_'+gait);
    const times=read(clip.samplers[0].input);
    const tracks=clip.channels.map(({sampler,target})=>({
      at:10*joints.indexOf(target.node)+{translation:0,rotation:3,scale:7}[target.path],
      width:target.path==='rotation'?4:3,values:read(clip.samplers[sampler].output)
    }));
    return {times,tracks,duration:times.at(-1)};
  });
  const pose=nodes[seat].extras.rider_local_xyzw;
  return {parent,inverse,rest,clips,anchor,offset:nodes[seat].translation,
    upper:joints.map(id=>head.test(nodes[id].name)),rider:riderJoints.flatMap(name=>pose[name])};
}

function sample({rest,clips},index,time) {
  const {times,tracks,duration}=clips[index], out=rest.slice();
  const at=((time%duration)+duration)%duration;
  let i=1;
  while(i<times.length-1 && times[i]<at) i++;
  const f=Math.min(1,Math.max(0,(at-times[i-1])/(times[i]-times[i-1])));
  for(const {at:to,width,values} of tracks) {
    const a=(i-1)*width, b=i*width;
    for(let k=0;k<width;k++) out[to+k]=values[a+k];
    if(width===4) turn(out,to,values,b,f);
    else for(let k=0;k<3;k++) out[to+k]+=(values[b+k]-values[a+k])*f;
  }
  return out;
}
// Normalized lerp on the short arc. Neighboring keys are 30 ms apart.
function turn(out,o,q,i,f) {
  const side=out[o]*q[i]+out[o+1]*q[i+1]+out[o+2]*q[i+2]+out[o+3]*q[i+3]<0?-f:f;
  let size=0;
  for(let k=0;k<4;k++) {
    out[o+k]=out[o+k]*(1-f)+q[i+k]*side;
    size+=out[o+k]**2;
  }
  size=Math.sqrt(size);
  for(let k=0;k<4;k++) out[o+k]/=size;
}
function blend(pose,next,weight) {
  for(let j=0;j<pose.length/10;j++) {
    const w=typeof weight==='number'?weight:weight(j), at=10*j;
    if(w<=0) continue;
    for(const k of [0,1,2,7,8,9]) pose[at+k]+=(next[at+k]-pose[at+k])*w;
    turn(pose,at+3,next,at+3,w);
  }
}
const ease=x=>{const t=Math.min(1,Math.max(0,x));return t*t*(3-2*t)};

function multiply(out,o,a,i,b,j) {
  for(let c=0;c<4;c++) for(let r=0;r<4;r++) {
    out[o+4*c+r]=a[i+r]*b[j+4*c]+a[i+4+r]*b[j+4*c+1]+a[i+8+r]*b[j+4*c+2]+a[i+12+r]*b[j+4*c+3];
  }
}
function local(p,o) {
  const [tx,ty,tz,x,y,z,w,sx,sy,sz]=p.subarray(o,o+10);
  return [(1-2*(y*y+z*z))*sx,2*(x*y+z*w)*sx,2*(x*z-y*w)*sx,0,
    2*(x*y-z*w)*sy,(1-2*(x*x+z*z))*sy,2*(y*z+x*w)*sy,0,
    2*(x*z+y*w)*sz,2*(y*z-x*w)*sz,(1-2*(x*x+y*y))*sz,0,tx,ty,tz,1];
}

// Trot joins as the animal leaves a halt. The top gait joins between the
// fastest mounted walk (4.03 m/s) and the slowest mounted run (6.16 m/s).
export function gaitWeights(speed) {
  return [ease((speed-.1)/.8),ease((speed-4.3)/1.4)];
}
function advance(id,kind,t,speed,emote) {
  let s=riders.get(id);
  if(!s || s.kind!==kind) {
    if(riders.size>128) for(const [key,old] of riders) if(t-old.last>5) riders.delete(key);
    riders.set(id,s={kind,last:t,trot:0,run:0,emote:-1,since:0});
  }
  const dt=Math.min(.1,Math.max(0,t-s.last));
  s.last=t;
  s.trot+=dt*Math.min(1.4,speed/3.2);
  s.run+=dt*Math.min(1.3,Math.max(.7,speed/5.6));
  if(emote!==s.emote) {
    s.emote=emote;
    s.since=t;
  }
  return s;
}

/** Write the mount palette, animated seat and rider joints for one frame. */
export function poseMount(id,mount,t,speed,emote,out) {
  const kind=mount || (id===Number(sessionState.character?.char_id)?trial:0);
  if(!rigs || !kind) return 0;
  const rig=rigs[kind-1], s=advance(id,kind,t,speed,emote);
  const pose=sample(rig,0,t), [trot,run]=gaitWeights(speed);
  if(trot>0) blend(pose,sample(rig,1,s.trot),trot);
  if(run>0) blend(pose,sample(rig,2,s.run),run);
  const age=t-s.since, end=rig.clips[3].duration;
  if(emote>=0 && age<end) {
    const w=ease(Math.min(age,end-age)/.2);
    blend(pose,sample(rig,3,age),j=>rig.upper[j]?w:w*(1-trot));
  }
  const world=new Float32Array(rig.parent.length*16);
  for(let j=0;j<rig.parent.length;j++) {
    const matrix=local(pose,10*j);
    if(j) multiply(world,16*j,world,16*rig.parent[j],matrix,0);
    else world.set(matrix);
    multiply(out,16*j,world,16*j,rig.inverse,16*j);
  }
  const [x,y,z]=rig.offset;
  multiply(out,SEAT,world,16*rig.anchor,[1,0,0,0,0,1,0,0,0,0,1,0,x,y,z,1],0);
  out.set(rig.rider,JOINTS);
  return kind;
}

let failed=false;
// Called inside the WASM frame. A bad pose leaves the hero on foot.
window.mountPose=(...args)=>{
  try { return poseMount(...args); }
  catch(error) {
    if(!failed) console.error('Mount pose',error);
    failed=true;
    return 0;
  }
};

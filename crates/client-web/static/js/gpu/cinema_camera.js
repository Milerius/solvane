// The ABI already contains forward [0,w] eye depth. Convert a private copy
// to [w,0] exactly once, leaving the forward shadow matrix and WASM intact.
export const cameraBytes=640;
export function reverseFrame(source,target=new Float32Array(116)) {
  target.set(source);
  for(let i=2;i<16;i+=4) target[i]=source[i+1]-source[i];
  return target;
}

function inverse(input) {
  const block=new Float64Array(32);
  for(let r=0;r<4;r++) {
    for(let c=0;c<4;c++) block[r*8+c]=input[c*4+r];
    block[r*8+r+4]=1;
  }
  for(let i=0;i<4;i++) {
    const row=i*8;
    let pivot=row;
    for(let p=row+8;p<32;p+=8) if(Math.abs(block[p+i])>Math.abs(block[pivot+i])) pivot=p;
    const d=block[pivot+i];
    if(Math.abs(d)<1e-10) throw Error('Singular camera');
    for(let j=0;j<8;j++) {
      const t=block[row+j];
      block[row+j]=block[pivot+j]/d;
      if(pivot!==row) block[pivot+j]=t;
    }
    for(let p=0;p<32;p+=8) if(p!==row) {
      const factor=block[p+i];
      for(let j=0;j<8;j++) block[p+j]-=block[row+j]*factor;
    }
  }
  return Float32Array.from({length:16},(_,i)=>block[(i%4)*8+4+(i>>2)]);
}

const dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const unit=a=>{ const len=Math.max(1e-8,Math.hypot(...a)); return a.map(x=>x/len); };
const plus=(a,b,k)=>a.map((x,i)=>x+k*b[i]);
const sat=x=>Math.min(1,Math.max(0,x));
const row=(f,i)=>[f[i],f[4+i],f[8+i]];
const knots=[[0,-16,58],[90,0,90],[180,13,110],[360,58,150],[470,72,180],
  [580,47,214],[720,0,270],[840,-18,308],[930,-32,360],[1000,-16,418]];

// Follow the signed solar path. FrameUniforms.sun_dir switches to the moon
// below the horizon and cannot distinguish a low sun from lantern night.
export function solar(day) {
  let prev=knots[0];
  for(const next of knots.slice(1)) {
    if(day<=next[0]) {
      const t=sat((day-prev[0])/(next[0]-prev[0]));
      const radians=i=>(prev[i]+(next[i]-prev[i])*t)*Math.PI/180;
      const elevation=radians(1),azimuth=radians(2),r=Math.cos(elevation);
      return [Math.sin(azimuth)*r,Math.sin(elevation),-Math.cos(azimuth)*r,elevation];
    }
    prev=next;
  }
  return solar(0);
}

function orientation(f) {
  // Clip W is positive eye depth. The sight-line uniform instead follows a
  // cutaway target which can be behind the eye during the arrival flight.
  const w=row(f,3);
  const forward=unit(dot(w,w)>.5?w:[-f[36],-f[37],-f[38]]);
  const x=row(f,0), y=row(f,1), ox=dot(x,forward), oy=dot(y,forward);
  const a=plus(x,forward,-ox), b=plus(y,forward,-oy);
  const sx=1/Math.max(.25,Math.hypot(...a)), sy=1/Math.max(.25,Math.hypot(...b));
  return {eye:[f[32],f[33],f[34]],right:unit(a),up:unit(b),forward,sx,sy,ox,oy};
}

export function shotDistance(frame,arrival,feet) {
  if(!arrival) return 1/frame[39];
  const [x,y,z,,,,weight]=arrival;
  const home=[feet[0],feet[1]+1.05,feet[2]];
  const target=[x,y,z].map((p,i)=>home[i]+weight*(p-home[i]));
  return Math.max(.1,Math.hypot(...target.map((p,i)=>p-frame[32+i])));
}

const ends=[18,55,140];
const tangent=Math.tan(.00465);
export function fitCascade(view,light,layer,resolution) {
  const {eye,right,up,forward,sx,sy,ox,oy}=view;
  const near=layer?ends[layer-1]*.90:0,far=ends[layer],mid=(near+far)/2;
  const axis=plus(plus(forward,right,-ox*sx),up,-oy*sy);
  const center=plus(eye,axis,mid);
  const half=(far-near)/2;
  const extent=Math.hypot((far+half*Math.abs(ox))*sx,(far+half*Math.abs(oy))*sy,half);
  const radius=Math.ceil(extent*8)/8/(1-20/resolution);
  const texel=2*radius/resolution, span=2*radius+120;
  const x=unit(cross(Math.abs(light[1])>.985?[0,0,1]:[0,1,0],light));
  const y=cross(light,x), vp=new Float32Array(16);
  for(let c=0;c<3;c++) vp.set([x[c]/radius,y[c]/radius,-light[c]/span,0],4*c);
  const snapped=v=>-Math.round(dot(center,v)/texel)*texel/radius;
  vp.set([snapped(x),snapped(y),(dot(light,center)+radius+120)/span,1],12);
  return {vp,texel,span};
}

const retention=[1,.40,.70,.26];
// A poll anchors the 10 Hz clock. Interpolate up to one poll ahead, then drain.
// The display path also works for a replay with only a frozen FrameView.
export class Rain {
  film=new Float32Array(4);
  pool=new Float32Array(4);
  update(frame,now,snapshot,zone) {
    const fresh=!this.previous || zone!==this.zone || now-this.previous>60000;
    let dt=fresh?0:Math.min(15,Math.max(0,(now-this.previous)/1000));
    let rain=frame[41]===3?sat(frame[42]):0;
    if(snapshot) {
      if(fresh || this.preview!==snapshot.override) this.tick=undefined;
      const elapsed=Math.max(0,now-snapshot.received);
      const tick=snapshot.tick+elapsed/100;
      if(elapsed>15000) rain=0;
      if(this.tick!=null) dt=Math.min(15,Math.max(0,tick-this.tick)*.1);
      this.tick=Math.max(this.tick??tick,tick);
    }
    const reset=fresh || this.preview!==snapshot?.override;
    this.preview=snapshot?.override;
    this.zone=zone;
    this.previous=now;
    const exposure=frame[47]>.5?0:1;
    for(let i=0;i<4;i++) {
      const s=retention[i], r=rain*exposure;
      let f=reset?r:this.film[i], p=reset?r*rain*s:this.pool[i];
      for(let left=dt;left>0;left-=.1) {
        const step=Math.min(left,.1);
        f=sat(f+step*(.5*r*(1-f)-.035*(1-r)*f));
        p=sat(p+step*(.115*r*f*s-(.016+.025*(1-s))*(1-r)));
      }
      this.film[i]=f*exposure;
      this.pool[i]=p*exposure;
    }
  }
}

export function lensGain(frame,doc=globalThis.document) {
  const body=doc?.body;
  if(!body || body.dataset?.screen!=='world' || frame[51]>0 || frame[111] || frame[109]<=0 ||
     body.matches?.('.combat,.fitting')) return 0;
  if(body.classList.contains('arriving')) return 3;
  const open=id=>doc.getElementById?.(id)?.open;
  return (open('quest-modal') || open('npc-modal')) && frame[39]>1/3.5?5:0;
}

export class CinemaCamera {
  words=new Float32Array(cameraBytes/4);
  rain=new Rain();
  previous=new Float32Array(16);
  layers=[];
  serial=0;
  constructor(cinema,resolution) {
    this.count=cinema?3:2;
    this.resolution=resolution;
  }
  prepare(f,{size,output,now,isle,step,snapshot,cut=false,casters,gain=lensGain(f),distance=1/f[39]}) {
    const u=this.words,v=orientation(f), light=unit([f[112],f[113],f[114]]);
    cut ||= !this.serial || this.isle!==isle || Math.hypot(...plus(v.eye,this.eye??v.eye,-1))>4 ||
      dot(this.front??v.forward,v.forward)<.88 || this.casters!==casters;
    const changed=cut || dot(light,this.light)<.99996;
    const update=[];
    for(let i=0;i<this.count;i++) {
      if(changed || this.serial%(1<<i)===0) {
        const layer=this.layers[i]=fitCascade(v,light,i,this.resolution);
        u.set(layer.vp,16*i);
        u[100+i]=layer.texel;
        u[104+i]=layer.span;
        update.push(i);
      }
    }
    const inv=inverse(f);
    u.set(cut?inv:u.subarray(48,64),80);
    u.set(inv,48);
    u.set(cut?f.subarray(0,16):this.previous,64);
    this.previous.set(f.subarray(0,16));
    u.set([...ends,this.count],96);
    u[103]=1/this.resolution;
    u[107]=tangent;
    u.set([...size,1/size[0],1/size[1]],108);
    u.set([...output,1/output[0],1/output[1]],112);
    const sun=solar(f[40]);
    u.set(sun,116);
    const dt=Math.max(.001,Math.min(.1,(now-(this.last??now))/1000));
    const exposure=1.04+.27*sat(-sun[1]*4)+.065*f[42];
    const focus=cut || gain!==this.gain?distance:distance+(u[121]-distance)*Math.exp(-dt/.18);
    u.set([cut?exposure:exposure+(u[120]-exposure)*Math.exp(-dt*2),focus,gain,step],120);
    const wind=f[110]*.21;
    u.set([.65+.25*Math.cos(wind),.30+.24*Math.sin(wind),Number(isle),Number(f[109]>0)],124);
    this.rain.update(f,now,snapshot,snapshot?.zone??isle);
    u.set(this.rain.film,128);
    u.set(this.rain.pool,132);
    const z=dot(row(f,2),v.forward), k=f[14]-z*f[15];
    u.set([z,k,.5*size[1]/v.sy,Number(cut)],136);
    u.set([...v.right,0,...v.up,0,...v.forward.map(n=>-n),0],140);
    u.set([v.sx,v.sy,v.ox,v.oy],152);
    u.set([this.serial%4096,dt,f[51],0],156);
    this.isle=isle; this.front=v.forward; this.eye=v.eye; this.light=light;
    this.serial++; this.last=now; this.gain=gain; this.casters=casters;
    return {update,cut,gain};
  }
}

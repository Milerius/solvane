// Lay out centre crops at matched camera and contact times.
// All silhouettes, haze and glints come from Dawn.
import { execFileSync } from 'node:child_process';
import { join } from 'node:path';

const ink='#0e1c27',blue='#193341',paper='#f7f2e7',brass='#efc783',muted='#b4c6ce';
const font='/System/Library/Fonts/Supplemental/';
const serif=font+'Georgia.ttf',sans=font+'Arial.ttf',bold=font+'Arial Bold.ttf';
const plates=[
  ['solar','Solar','Sun pillar','#ffc16d'],
  ['gale','Gale','Wind crescent','#90efff'],
  ['root','Root','Bramble crown','#89ecaa'],
  ['tide','Tide','Wave crest','#78baff'],
  ['guard','Shield','Chime barrier','#a2d8ff'],
  ['heal','Heal','Rising wisps','#e6e597'],
  ['backstab','Heavy backstab','Impact flare','#ff9274'],
  ['blink','Blink','Departure and arrival','#cabafa']
];

export function sheet(folder,output) {
  const size=3200,margin=56,gap=24,flight=264,strip=flight+gap;
  const args=['-size',size+'x'+(2552+strip),'xc:'+ink,'-density','72'];
  function label(text,x,y,face,points,color,spacing=0,gravity='NorthWest') {
    args.push('-gravity',gravity,'-font',face,'-pointsize',points,'-fill',color,'-kerning',spacing,
      '-stroke','none','-annotate','+'+x+'+'+y,text,'-gravity','NorthWest');
  }
  function line(a,b,c,d,stroke,width=1) {
    args.push('-stroke',stroke,'-strokewidth',width,'-draw',`line ${a},${b} ${c},${d}`);
  }
  function compass(x,y) {
    const point=(i,r)=>[x+r*Math.cos(i*Math.PI/8),y+r*Math.sin(i*Math.PI/8)].join(',');
    args.push('-fill','none','-stroke',brass,'-strokewidth',2,'-draw',`circle ${x},${y} ${x+36},${y}`);
    const vertices=Array.from({length:16},(_,i)=>point(i,i%2?14:i%4?39:54));
    args.push('-draw','polygon '+vertices.join(' '),'-fill',brass,'-stroke','none',
      '-draw',`circle ${x},${y} ${x+8},${y}`);
  }
  function section(y,title,caption) {
    line(margin,y,size-margin,y,'#577180',2);
    label(title,margin,y+11,serif,44,paper);
    label(caption,margin,y+23,bold,25,brass,3,'NorthEast');
  }
  function tile(index,preset,columns,y,flying=false) {
    const w=(size-2*margin+gap)/columns-gap;
    const x=margin+(index%columns)*(w+gap);
    const [key,name,detail,color]=plates[index];
    const file=preset+'-'+key+(flying?'-flight':'')+'.png';
    args.push('(',join(folder,file),'-filter','Lanczos','-resize',w+'x'+w);
    if(flying) args.push('-gravity','Center','-crop',w+'x'+flight+'+0-17','+repage','-gravity','NorthWest');
    args.push(')','-geometry','+'+x+'+'+y,'-composite');
    if(flying) return;
    line(x,y+w,x+w-1,y+w,blue,4);
    line(x,y+w,x+Math.round(w*.22),y+w,color,4);
    if(columns===4) {
      label(name,x,y+w+15,serif,43,paper);
      label(detail.toUpperCase(),size-x-w+9,y+w+29,bold,21,muted,2,'NorthEast');
    } else {
      label(name,x,y+w+14,sans,32,paper);
    }
  }
  compass(margin+54,88);
  label('SOLVANE',margin+142,22,bold,26,brass,10);
  label('Sun-Ink Cinema',margin+140,59,serif,79,paper);
  label('WAVE 36',margin,27,bold,26,brass,6,'NorthEast');
  label('Elemental combat',margin,67,serif,54,paper,0,'NorthEast');
  section(164,'Cinema 4K','DAWN METAL   /   3840 × 2160');
  for(let i=0;i<4;i++) tile(i,'cinema4k',4,245,true);
  for(let i=0;i<8;i++) tile(i,'cinema4k',4,strip+(i<4?245:1092));
  section(strip+1942,'Low','DAWN METAL   /   1920 × 1080');
  for(let i=0;i<8;i++) tile(i,'low',8,strip+2023);
  line(margin,strip+2477,size-margin,strip+2477,'#577180',2);
  label('WebGPU   /   Offscreen captures',margin,strip+2493,sans,26,muted);
  label('Matched camera and impact times',margin,strip+2493,sans,26,muted,0,'NorthEast');
  args.push('-strip','-depth',8,'-define','png:compression-level=9','PNG24:'+output);
  execFileSync('magick',args.map(String));
  console.log('Sheet',output);
}

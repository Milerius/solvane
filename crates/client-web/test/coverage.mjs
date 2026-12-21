// Reproduce the exporter's Courier panel selection from the GLBs. Checking
// connectivity catches missing tips where the mask changes inside a triangle.
import test from 'node:test';
import assert from 'node:assert/strict';
import { inflateSync } from 'node:zlib';
import { readFileSync } from 'node:fs';
import { html, read } from './fixture.mjs';

function greenChannel(png) {
  const width=png.readUInt32BE(16),height=png.readUInt32BE(20),parts=[];
  assert.equal(png[24],8);
  assert.equal(png[25],6);
  for(let i=8;i<png.length;) {
    const n=png.readUInt32BE(i);
    if(png.toString('ascii',i+4,i+8)==='IDAT') parts.push(png.subarray(i+8,i+8+n));
    i+=n+12;
  }
  const bytes=inflateSync(Buffer.concat(parts)),stride=4*width+1;
  for(let i=0;i<bytes.length;i+=stride) {
    assert.equal(bytes[i],1,'The exporter uses PNG Sub rows');
    for(let j=6;j<stride;j+=4) bytes[i+j]+=bytes[i+j-4];
  }
  return (u,v)=>bytes[(Math.floor(v*height)%height)*stride+2+4*(Math.floor(u*width)%width)];
}

function panels(primitive,access,hair) {
  const {JOINTS_0,WEIGHTS_0,TEXCOORD_0}=primitive.attributes;
  const joints=access(JOINTS_0), weights=access(WEIGHTS_0), uv=access(TEXCOORD_0);
  const indices=access(primitive.indices);
  const groups=Array.from({length:uv.length/8},(_,i)=>i);
  function root(i) {
    while(groups[i]!==i) i=groups[i]=groups[groups[i]];
    return i;
  }
  for(let t=0;t<indices.length;t+=6) {
    const id=root(indices.readUInt16LE(t));
    groups[root(indices.readUInt16LE(t+2))]=id;
    groups[root(indices.readUInt16LE(t+4))]=id;
  }
  const hide=new Set();
  for(let i=0;i<groups.length;i++) {
    const w=weights.subarray(i*4,i*4+4);
    const joint=joints[i*4+w.indexOf(Math.max(...w))];
    if(joint===6 || (joint===5 && hair(uv.readFloatLE(i*8),uv.readFloatLE(i*8+4))>127)) hide.add(root(i));
  }
  const spans=[];
  for(let t=0;t<indices.length;t+=6) {
    if(!hide.has(root(indices.readUInt16LE(t)))) continue;
    if(spans.at(-1)?.[1]===t/6) spans.at(-1)[1]++;
    else spans.push([t/6,t/6+1]);
  }
  return spans;
}

test('hood suppression removes precisely the connected upper and side hair panels on all six rigs',()=>{
  const meta=JSON.parse(read('../../assets/runtime/equipment_sets_meta.json'));
  assert.deepEqual(Object.entries(meta.items).filter(([,m])=>m.suppress_hair).map(([id,m])=>[id,m.node]),
    [['helm_ranger_hood','Equip_Helm_3']]);
  const source=read('src/render3d/hero/coverage.rs');
  const actual=[...source.matchAll(/\((\d+),\s*(\d+)\)\s*=>\s*&\[([^\]]+)\]/g)].map(([,id,p,ranges])=>
    [Number(id),Number(p),[...ranges.matchAll(/\((\d+),\s*(\d+)\)/g)].map(([,a,b])=>[Number(a),Number(b)])]);
  const expected=[];
  const files=[...html.matchAll(/data-class="(\d+)"[^>]+data-glb="(hero_\w+\.glb)"/g)];
  assert.equal(files.length,6);
  for(const [,id,file] of files) {
    const data=readFileSync(new URL('../../../assets/runtime/'+file,import.meta.url));
    const n=data.readUInt32LE(12),doc=JSON.parse(data.toString('utf8',20,20+n));
    const view=i=>{
      const v=doc.bufferViews[i],start=n+28+(v.byteOffset??0);
      return data.subarray(start,start+v.byteLength);
    };
    const hair=greenChannel(view(doc.images[2].bufferView));
    for(const [p,primitive] of doc.meshes[0].primitives.entries()) {
      const spans=panels(primitive,i=>view(doc.accessors[i].bufferView),hair);
      if(spans.length) expected.push([Number(id),p,spans]);
    }
  }
  assert.deepEqual(actual,expected);
});

test('both Act I headpieces hide the exact upper and side hair triangles on all six original rigs',()=>{
  const {items,coverage}=JSON.parse(read('../../assets/runtime/equipment_act1_ext_meta.json'));
  const mask=coverage.bits.HAIR_UPPER | coverage.bits.HAIR_SIDE;
  const hats=Object.values(items).filter(item=>item.suppress_hair && item.coverage_mask===mask);
  assert.deepEqual(hats.map(item=>item.item_id),['helm_thistledown','helm_amber_bough']);
  const source=read('src/render3d/hero/wearables.rs');
  const actual=new Map();
  for(const [,classes,p,ranges] of source.matchAll(/\(([\d |]+),\s*(\d+)\)\s*=>\s*&\[([^\]]+)\]/g)) {
    const spans=Array.from(ranges.matchAll(/\((\d+),\s*(\d+)\)/g),([,a,b])=>[Number(a),Number(b)]);
    for(const id of classes.split('|')) actual.set(Number(id)+'/'+p,spans);
  }
  const files=[...html.matchAll(/data-class="(\d+)"[^>]+data-glb="(hero_\w+\.glb)"/g)];
  assert.equal(files.length,6);
  for(const [,id,file] of files) {
    const data=readFileSync(new URL('../../../assets/runtime/'+file,import.meta.url));
    const n=data.readUInt32LE(12),doc=JSON.parse(data.toString('utf8',20,20+n));
    const {HAIR_UPPER,HAIR_SIDE}=coverage.heroes[file];
    for(const [p,primitive] of doc.meshes[0].primitives.entries()) {
      const flags=new Uint8Array(doc.accessors[primitive.attributes.POSITION].count);
      for(const [group,first,last] of [...HAIR_UPPER,...HAIR_SIDE]) if(group===p) {
        assert.ok(first>=0 && last<=flags.length);
        flags.fill(1,first,last);
      }
      const access=doc.accessors[primitive.indices], view=doc.bufferViews[access.bufferView];
      assert.equal(access.componentType,5123);
      const start=n+28+(view.byteOffset??0)+(access.byteOffset??0);
      const spans=[], key=id+'/'+p;
      for(let t=0;t<access.count/3;t++) {
        const hidden=[0,2,4].map(o=>flags[data.readUInt16LE(start+6*t+o)]);
        assert.ok(hidden.every(flag=>flag===hidden[0]),file+' split face');
        if(!hidden[0]) continue;
        if(spans.at(-1)?.[1]===t) spans.at(-1)[1]++;
        else spans.push([t,t+1]);
      }
      assert.deepEqual(actual.get(key)??[],spans,file+' primitive '+p);
      actual.delete(key);
    }
  }
  assert.equal(actual.size,0);
});

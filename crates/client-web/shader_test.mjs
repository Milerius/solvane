import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

const shaders=new URL('./src/render3d/',import.meta.url);
const read=file=>readFileSync(new URL(file,shaders),'utf8');
const f=Math.fround;
const sqrt=x=>f(Math.sqrt(x));

// Match the GLSL expression as well as reading its coefficients. Emulate
// separate highp products and adds, including round-off at the sRGB knee.
function coefficients(source,expression) {
  const pattern=expression.split('#')
    .map(part=>part.replace(/[.*+?^$()|{}[\]\\]/g,'\\$&'))
    .join('(-?\\d*\\.\\d+)');
  const match=source.replace(/\s/g,'').match(new RegExp(pattern));
  assert.ok(match,'missing transfer expression '+expression);
  return match.slice(1).map(f);
}
function polynomial(x,[a,b,c,d,e]) {
  const tail=f(d-f(e*x));
  return f(a+f(x*f(b+f(x*f(c+f(x*tail))))));
}
function texture(x,power,[a,b,c]) {
  const s=sqrt(x);
  return f(f(x*(power===2?x:s))*f(f(a+f(b*sqrt(s)))-f(c*s)));
}

test('shader transfer functions stay monotone with sub-0.002 absolute error',t=>{
  const lighting=read('light.frag'), visibility=read('visibility.glsl');
  const srgb=coefficients(lighting,
    'vec3hi=#+rgb*(#+rgb*(#+rgb*(#-#*rgb)));returnmix(rgb/12.92,hi,step(.04045,rgb))');
  const gamma=coefficients(visibility,
    'vec3q=sqrt(sqrt(v));returnq*(#+q*(#+q*(#+q*(#-#*q))))');
  const leaf=coefficients(visibility,'vec3s=sqrt(x);returnx*x*(#+#*sqrt(s)-#*s)');
  const bark=coefficients(read('botanical.frag'),
    'vec3s=sqrt(detail);base*=detail*s*(#+#*sqrt(s)-#*s)*2.2');
  const linear=x=>x<f(.04045)?f(x/f(12.92)):polynomial(x,srgb);
  const film=x=>{const q=sqrt(sqrt(x));return f(q*polynomial(q,gamma));};
  function check(name,curve,reference) {
    let worst=0;
    for(const power of [1,4]) {
      let last=0;
      for(let i=0;i<=100000;i++) {
        const x=f((i/100000)**power), next=curve(x);
        if(next+1e-6<last) assert.fail(name+' decreased at '+x);
        worst=Math.max(worst,Math.abs(next-reference(x)));
        last=next;
      }
    }
    t.diagnostic(name+' max absolute error '+worst.toPrecision(6));
    assert.ok(worst<.00025,name);
  }
  check('toLinear',linear,x=>x<.04045?x/12.92:((x+.055)/1.055)**2.4);
  check('film',film,x=>x**.454545);
  check('botanical film',film,x=>x**.4545);
  check('linear22',x=>texture(x,2,leaf),x=>x**2.2);
  check('bark',x=>texture(x,1.7,bark)*2.2,x=>x**1.7*2.2);
  assert.ok(Math.abs(linear(f(.04045))-.04045/12.92)<1e-8);
});

test('lighting and effects use no general power intrinsics',()=>{
  for(const name of readdirSync(shaders).filter(n=>/\.(frag|glsl|vert)$/.test(n))) {
    assert.doesNotMatch(read(name).replace(/\/\/[^\n]*/g,''),/\bpow\s*\(/,name);
  }
});

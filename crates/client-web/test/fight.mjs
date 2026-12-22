// One live fight behind a scripted WASM module, shared by the timeline and camera tests.
import { fixture } from './fixture.mjs';

// [hp,max,shield,ap,mp,lp,max lp,ally,burn,poison,root,tile,lock,dodge,level,
//  four resistances,room hp,room shield,facing,flags,bonus ap,bonus mp,
//  four masteries,species,unowned,order,initiative,rank]
export function unit({hp=80,max=100,shield=0,ap=6,mp=3,ally=1,tile=0,flags=0,burn=0,kind=255,unowned=0,order=1,rank=0,res=[100,100,100,100]}) {
  return [hp,max,shield,ap,mp,6,6,ally,burn,0,0,tile,34,25,4,...res,hp,shield,1,flags,0,0,4,0,0,0,kind,unowned,order,55,rank];
}

export async function fight(overrides={},env) {
  const f=await fixture(undefined,undefined,undefined,undefined,env);
  f.get('char-modal').close();
  const log=[];
  const s={turn:1,mine:1,slot:255,phase:1,local:0,acting:0,playback:0,pending:0,ready:0,ticks:0,revision:1,
    order:[0,2,1,3],anchors:[],hover:255,forecast:[0],profile:0,mode:1,view:0,legal:true,
    units:[unit({tile:78}),unit({tile:70,order:0,unowned:1}),
      unit({ally:0,tile:90,hp:20,shield:10,kind:0,rank:8,flags:1|2,burn:2,res:[115,60,100,100]}),unit({ally:0,tile:91,kind:9})],
    pads:[78,65,91,64,66,52,87,86,88,100,74,101],...overrides};
  Object.assign(f.game,{
    combat_stats:()=>[4,s.pending,s.turn,s.mine,s.slot,0,s.phase,s.local,s.acting,s.playback,0,0],
    combat_unit:id=>s.units[id]??[],combat_name:i=>i>=4?'Fighter '+(i-4):'Spell',
    combat_spell:slot=>slot<4?[2,0,1,4,0,25,0,0,0,0,1,0,0]:[],
    combat_revision:()=>s.revision,combat_hover:()=>s.hover,combat_forecast:()=>s.forecast,combat_floaters:()=>s.anchors,
    formation:()=>[240,s.ready,0,0,0,0,8,0,...s.order],turn_clock:()=>s.ticks,deployment:()=>s.pads,
    encounter_id:()=>2,face_direction(){},
    combat_card:(id,act)=>{log.push(['card',id,act]);return act && s.legal;},
    // A read has no effect and is polled on every frame, so only calls are logged.
    combat_camera:(op,x,y)=>{
      if(op!==255) log.push(['camera',op,x,y]);
      if(op===0) s.mode=3;
      if(op===1) s.mode=1;
      if(op===2) s.profile=x;
      return s.mode;
    },
    board_view:op=>{
      const board=s.view%3, walls=Math.floor(s.view/3);
      if(op===0) s.view=(board+1)%3+3*walls;
      if(op===1) s.view=board+3*((walls+1)%3);
      return s.view;
    },
    deploy:tile=>log.push(['deploy',tile]),combat_action:a=>log.push(['action',a]),
    combat_click:(x,y)=>{log.push(['click',x,y]);return s.legal;},cancel_selection:()=>{log.push(['cancel']);return s.slot!==255;}
  });
  const frame=f.app.combatHud(f.game,()=>{},f.hud,{combat(){}});
  const draw=()=>{s.revision++;frame();};
  frame();
  f.app.worldKeys(f.game,{},()=>{},()=>{},()=>{},f.hud);
  const press=(code,extra={})=>f.env.window.onkeydown({code,key:code==='Space'?' ':code,target:f.env.document.body,
    preventDefault(){},stopImmediatePropagation(){},...extra});
  return {...f,s,log,frame,draw,press,cards:()=>f.get('initiative').children};
}

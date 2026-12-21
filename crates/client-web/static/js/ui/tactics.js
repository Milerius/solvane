import { attr, get, node, prop, text, tr, visible } from '../state.js?v=32';

const copy={
  en:{
    flags:['Burned','Wet','Shocked','Rooted','Guarded','Hasted','Weakened','Poisoned'],
    direction:['North','East','South','West'], facing:'Facing', mastery:'Mastery',
    reward:'+25% XP & Loot', state:['Active','Completed','Failed'],
    goals:[
      ['Untouchable','Win without the party losing HP.'],
      ['Backstabber','Land at least one backstab.'],
      ['Blitz','Win each room in three rounds.'],
      ['Elemental Finisher','Finish with direct elemental spell damage.'],
      ['First Blood','Defeat a foe in round one before any hero falls.'],
      ['Vanguard','End every hero turn within two tiles of a foe.']
    ]
  },
  fr:{
    flags:['Brûlé','Mouillé','Électrisé','Enraciné','Protégé','Accéléré','Affaibli','Empoisonné'],
    direction:['Nord','Est','Sud','Ouest'], facing:'Orientation', mastery:'Maîtrise',
    reward:'+25% XP et butin',state:['En cours','Réussi','Échoué'],
    goals:[
      ['Intouchable','Gagner sans perdre de PV dans le groupe.'],
      ['Dans le dos','Frapper au moins une fois dans le dos.'],
      ['Éclair','Gagner chaque salle en trois tours.'],
      ['Final élémentaire','Finir par les dégâts directs d’un sort élémentaire.'],
      ['Premier sang','Vaincre un ennemi au premier tour avant toute perte alliée.'],
      ['Avant-garde','Finir chaque tour à deux cases ou moins d’un ennemi.']
    ]
  },
  es:{
    flags:['Quemado','Mojado','Electrificado','Enraizado','Protegido','Acelerado','Debilitado','Envenenado'],
    direction:['Norte','Este','Sur','Oeste'], facing:'Orientación', mastery:'Dominio',
    reward:'+25% XP y botín',state:['Activo','Completado','Fallido'],
    goals:[
      ['Intocable','Gana sin que el grupo pierda vida.'],
      ['Por la espalda','Golpea por la espalda al menos una vez.'],
      ['Relámpago','Gana cada sala en tres rondas.'],
      ['Final elemental','Acaba con daño directo de un hechizo elemental.'],
      ['Primera sangre','Derrota a un rival en la primera ronda antes de perder aliados.'],
      ['Vanguardia','Termina cada turno a dos casillas o menos de un rival.']
    ]
  },
  pt:{
    flags:['Queimado','Molhado','Eletrizado','Enraizado','Protegido','Acelerado','Enfraquecido','Envenenado'],
    direction:['Norte','Leste','Sul','Oeste'], facing:'Direção', mastery:'Maestria',
    reward:'+25% XP e saque',state:['Ativo','Concluído','Falhou'],
    goals:[
      ['Intocável','Vença sem o grupo perder vida.'],
      ['Pelas costas','Acerte pelo menos um ataque pelas costas.'],
      ['Relâmpago','Vença cada sala em três rodadas.'],
      ['Final elemental','Finalize com dano direto de um feitiço elemental.'],
      ['Primeiro sangue','Derrote um inimigo na primeira rodada antes de perder aliados.'],
      ['Vanguarda','Termine cada turno a até duas casas de um inimigo.']
    ]
  },
  ja:{
    flags:['火傷','濡れ','感電','束縛','防御','加速','弱体','毒'],
    direction:['北','東','南','西'],facing:'向き',mastery:'熟練度',
    reward:'XPと戦利品 +25%',state:['進行中','達成','失敗'],
    goals:[
      ['無傷','全員のHPを減らさず勝利する。'],
      ['背後の一撃','背後から一度以上攻撃する。'],
      ['電撃戦','各部屋で3ラウンド以内に勝利する。'],
      ['属性の一撃','属性魔法の直接ダメージでとどめを刺す。'],
      ['先制','第1ラウンドで味方が倒れる前に敵を倒す。'],
      ['前衛','毎ターン敵から2マス以内で終了する。']
    ]
  }
};
export const tacticalCopy=()=>copy[get('language').value] ?? copy.en;

let compassGame;
export function compass(game,facing,enabled,pending) {
  const dial=get('facing-compass'), labels=tacticalCopy();
  visible(dial,enabled);
  const cost='0 '+tr('combat_ap');
  attr(dial,'aria-label',labels.facing+' · '+cost);
  if(compassGame!==game || !dial.firstElementChild) {
    dial.replaceChildren(...labels.direction.map((_,i)=>{
      const button=node('button','');
      button.onclick=()=>game.face_direction(i);
      return button;
    }),node('small',''));
    compassGame=game;
  }
  labels.direction.forEach((name,i)=>{
    const button=dial.children[i];
    text(button,name[0]);
    prop(button,'title',labels.facing+' · '+name+' · '+cost);
    attr(button,'aria-label',button.title);
    attr(button,'aria-pressed',i===facing);
    prop(button,'disabled',!enabled || !!pending);
  });
  text(dial.lastElementChild,cost);
}

export function challenge(id,status,terminal) {
  const {goals,reward,state}=tacticalCopy();
  for(const [key,show] of [['challenge',!terminal],['result-challenge',terminal]]) {
    const pill=get(key);
    visible(pill,show && goals[id]);
    if(pill.hidden) continue;
    const [name,condition]=goals[id];
    prop(pill.dataset,'status',['active','completed','failed'][status]);
    if(!pill.firstElementChild) pill.replaceChildren(...['strong','span','b','small'].map(tag=>node(tag,'')));
    const [heading,detail,bonus,progress]=pill.children;
    text(heading,['◆ ','✓ ','× '][status]+name);
    text(detail,condition);
    text(bonus,reward);
    text(progress,state[status]);
  }
}

export function angleBadge(angle) {
  if(angle!==25 && angle!==10) return;
  const key=angle===25?'backstab':'flank';
  return node('mark','+'+angle+'% '+tr('combat_'+key).toUpperCase()+(angle===25?'!':''),key);
}

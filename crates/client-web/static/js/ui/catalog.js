import { atelierCopy } from './atelier_copy.js?v=32';
import { swatches } from '../../client_web.js?v=32';
import { get, heroFiles, orders, tr } from '../state.js?v=32';

function dyeColors() {
  const colors=swatches();
  let offset=0;
  return [32,64,64,64].map(count=>Array.from({length:count},()=>{
    const rgb=colors.slice(offset,offset+3);
    offset+=3;
    return '#'+Array.from(rgb,v=>v.toString(16).padStart(2,'0')).join('');
  }));
}
// UI-only labels that have no equivalent in the shared world catalog.
const combatCopy={
  en:['Turn','Continue','Return to Plaza','Heal','Defeated!','Blink','Push','Lv.'],
  fr:['Tour','Continuer','Retour à la place','Soin','Vaincu !','Téléportation','Poussée','Niv.'],
  es:['Turno','Continuar','Volver a la plaza','Cura','¡Derrotado!','Teletransporte','Empuje','Nv.'],
  pt:['Turno','Continuar','Voltar à praça','Cura','Derrotado!','Teleporte','Empurrão','Nv.'],
  ja:['ターン','続ける','広場に戻る','回復','撃破！','瞬間移動','押し出し','Lv.']
};
const waveCopy={
  en:["Ally’s turn","Enemy turn","Choose starting tile · Ready to begin","Choose starting tile · Waiting for leader","Weak!","Resist","Burn","Poison","Max HP","Damage","Lock","Dodge","Owned","Chat","Charms"],
  fr:["Tour de l’allié","Tour ennemi","Choisissez une case · Prêt au combat","Choisissez une case · En attente du chef","Faiblesse !","Résistance","Brûlure","Poison","PV max","Dégâts","Tacle","Fuite","Acquis","Chat","Charmes"],
  es:["Turno aliado","Turno enemigo","Elige una casilla · Listo para empezar","Elige una casilla · Esperando al líder","¡Debilidad!","Resistencia","Quemadura","Veneno","PV máx.","Daño","Placaje","Esquiva","En posesión","Chat","Amuletos"],
  pt:["Turno aliado","Turno inimigo","Escolha uma casa · Pronto para começar","Escolha uma casa · Aguardando o líder","Fraqueza!","Resistência","Queimadura","Veneno","PV máx.","Dano","Bloqueio","Esquiva","Adquirido","Chat","Amuletos"],
  ja:["味方のターン","敵のターン","初期位置を選び、準備完了を押そう","初期位置を選択 · リーダーを待っています","弱点！","耐性","火傷","毒","最大HP","ダメージ","ロック","回避","所持済み","チャット","お守り"]
};
const words=()=>waveCopy[get('language').value] || waveCopy.en;
const interfaceCopy={
  ...atelierCopy,
  spellbook:['Spellbook','Grimoire','Grimorio','Grimório','魔導書'],
  orderMastery:['Order Mastery','Maîtrise de l’ordre','Dominio de la orden','Maestria da ordem','騎士団の熟練度'],
  spellAnatomy:['Spell Anatomy','Anatomie du sort','Anatomía del hechizo','Anatomia da magia','術式詳細'],
  professions:['Professions','Métiers','Oficios','Profissões','職業'],
  workshop:['Artisan Workshop','Atelier artisanal','Taller artesanal','Oficina artesanal','工房'],
  reserved:['reserved for quest','réservé à la quête','reservado para misión','reservado para missão','クエスト用'],
  crafted:['Crafted','Fabriqué','Fabricado','Fabricado','製作完了'],
  unavailable:['Refresh failed. Reopen to check inventory.','Actualisation impossible. Rouvrez l’inventaire.','Error al actualizar. Abre el inventario de nuevo.','Falha ao atualizar. Reabra o inventário.','更新できません。バッグを開き直してください。'],
  missing:['Missing materials','Matériaux manquants','Faltan materiales','Faltam materiais','素材不足'],
  returnStation:['Return to the workshop','Retournez à l’atelier','Vuelve al taller','Volte à oficina','工房に戻ってください'],
  uncertain:['Check inventory before crafting again.','Vérifiez votre inventaire avant de réessayer.','Revisa el inventario antes de volver a fabricar.','Confira o inventário antes de tentar novamente.','再製作する前にバッグを確認してください。'],
  bag:['Equipment & Bag','Équipement et sac','Equipo y bolsa','Equipamento e bolsa','装備とバッグ'],
  gear:['Gear','Équipement','Equipo','Equipamento','装備'],
  materials:['Materials','Matériaux','Materiales','Materiais','素材'],
  equipped:['Equipped','Équipé','Equipado','Equipado','装備中'],
  equip:['Equip','Équiper','Equipar','Equipar','装備する'],
  remove:['Remove','Retirer','Quitar','Remover','外す'],
  clear:['Clear','Effacer','Borrar','Limpar','クリア'],
  current:['Current','Actuel','Actual','Atual','現在'],
  preview:['Preview','Aperçu','Vista previa','Prévia','プレビュー'],
  unequip:['Unequip','Déséquiper','Desequipar','Desequipar','外す'],
  common:['Common','Commun','Común','Comum','コモン'],
  uncommon:['Uncommon','Peu commun','Poco común','Incomum','アンコモン'],
  rare:['Rare','Rare','Raro','Raro','レア'],
  mythic:['Mythic','Mythique','Mítico','Mítico','神話'],
  legendary:['Legendary','Légendaire','Legendario','Lendário','伝説'],
  relic:['Relic','Relique','Reliquia','Relíquia','レリック'],
  epic:['Epic','Épique','Épico','Épico','エピック'],
  vitality:['Vitality','Vitalité','Vitalidad','Vitalidade','体力'],
  unspent:['Unspent Points','Points disponibles','Puntos disponibles','Pontos disponíveis','未使用ポイント'],
  points:['pts','pts','pts','pts','pt'],
  gained:['Characteristic Points','points de caractéristiques','puntos de atributo','pontos de atributo','能力ポイント'],
  tactical:[
    'Walls [O] · Scenic / Semi-tactical / Tactical',
    'Murs [O] · Décor / Semi-tactique / Tactique',
    'Muros [O] · Escénico / Semitáctico / Táctico',
    'Paredes [O] · Cenário / Semitático / Tático',
    '壁 [O] · 風景 / セミ戦術 / 戦術'
  ],
  forfeit:['Forfeit','Abandonner','Rendirse','Desistir','降参'],
  threat:['Attack reach','Portée d’attaque','Alcance de ataque','Alcance de ataque','攻撃範囲'],
  afterMove:['After moving','Après déplacement','Tras moverse','Após mover','移動後'],
  expected:['Expected XP','XP prévue','XP prevista','XP prevista','獲得予定XP'],
  lethal:['Lethal','Mortel','Letal','Letal','致死'],
  broken:['Shield break','Bouclier brisé','Escudo roto','Escudo quebrado','シールド破壊'],
  summary:['Combat summary','Bilan du combat','Resumen del combate','Resumo do combate','戦闘結果'],
  dealt:['Damage dealt','Dégâts infligés','Daño infligido','Dano causado','与ダメージ'],
  taken:['Damage taken','Dégâts subis','Daño recibido','Dano recebido','被ダメージ'],
  defeated:['Enemies defeated','Ennemis vaincus','Enemigos derrotados','Inimigos derrotados','撃破数'],
  blocked:['Absorbed','Absorbés','Absorbido','Absorvido','吸収量'],
  level:['Level','Niveau','Nivel','Nível','レベル'],
  openStats:['Allocate Points','Répartir les points','Asignar puntos','Distribuir pontos','ポイントを割り振る'],
  harvested:['Harvested','Récoltes','Recolectados','Coletas','採取数'],
  victories:['Battles won','Victoires','Victorias','Vitórias','勝利数'],
  pick:['Select a socket or an item to compare.','Choisissez un emplacement ou un objet à comparer.','Elige una ranura o un objeto para comparar.','Escolha um espaço ou item para comparar.','スロットかアイテムを選んで比較します。'],
  atlas:['Solvane World Atlas','Atlas de Solvane','Atlas de Solvane','Atlas de Solvane','ソルヴェインの世界地図'],
  cast:['Select again to cast','Sélectionnez à nouveau pour lancer','Repite para lanzar','Selecione de novo para lançar','もう一度選択して発動'],
  need:['Requires','Requis','Requiere','Requer','必要'],
  locked:['Locked','Verrouillé','Bloqueado','Bloqueado','未解放'],
  region:['Region filters the world feed. Everyone receives your message.','Filtre régional. Tout le monde reçoit votre message.','Filtro regional. Todos reciben tu mensaje.','Filtro regional. Todos recebem sua mensagem.','地域は表示フィルターです。全員に送信されます。']
};
const ui=key=>interfaceCopy[key][Math.max(0,['en','fr','es','pt','ja'].indexOf(get('language').value))];
export function localizeAtelier() {
  for(const field of document.querySelectorAll('[data-caption]')) field.textContent=ui(field.dataset.caption);
  const search=get('bag-search');
  search.placeholder=ui('searchBag');
  search.setAttribute('aria-label',search.placeholder);
  const titles={'layout-stats':'sheet','layout-journal':'codex','layout-bag':'bag',
    'layout-reset':'resetLayout','menu-copy':'copyAddress','account-copy':'copyAddress'};
  const hotkeys={'layout-stats':'C','layout-journal':'J','layout-bag':'I'};
  for(const [id,key] of Object.entries(titles)) {
    const button=get(id);
    button.title=ui(key)+(hotkeys[id]?' ['+hotkeys[id]+']':'');
    button.setAttribute('aria-label',button.title);
  }
  for(const button of get('rarity-filter').children) {
    button.title=ui(button.dataset.rarity);
    button.setAttribute('aria-label',button.title);
  }
}
const elements=['elem_solar','elem_tide','elem_gale','elem_root'];
// The fitting buttons define atlas row order. Galeblade is class 6 on row 5.
const traits={
  0:['class_aegiswarden',0,1],1:['class_riftweaver',1,3],2:['class_hearthdruid',3,2],
  3:['class_golemsmith',3,2],4:['class_briarhex',0,2],6:['class_galeblade',2,3]
};
const catalog=new Map(orders.map(({dataset},row)=>{
  const id=+dataset.class;
  const [key,element,difficulty]=traits[id];
  const slug=key.slice('class_'.length);
  // The current five catalogs use hero_* for the display names.
  return [id,{row,element,difficulty,name:()=>tr(key) || tr(dataset.key),
    role:'order_role_'+slug,lore:'order_lore_'+slug}];
}));
const studioCopy={
  en:['Cloth','Trim','Power','Cancel'],fr:['Tissu','Galon','Puissance','Annuler'],
  es:['Tela','Borde','Potencia','Cancelar'],pt:['Tecido','Borda','Poder','Cancelar'],
  ja:['布','縁飾り','威力','キャンセル']
};
const studioWords=()=>studioCopy[get('language').value] || studioCopy.en;
function heroLook(hero) {
  const look=new Uint8Array(hero.appearance_bytes);
  // Older saves can refer to a reserved Order.
  if(!heroFiles.has(look[0])) look[0]=0;
  return look;
}

export { catalog, combatCopy, dyeColors, elements, heroLook, studioWords, ui, words };

// Nameplate ornaments and Trivet as inline vectors (ADR-0040). No atlas, no WASM.
import { node } from '../state.js?v=32';
import { svg } from './gilded.js?v=32';

// A shape is [path, fill, stroke, width, class]. Each piece has its own origin:
// crest at the ribbon's upper edge, wing at its outer end (drawn leftward and
// mirrored), pendant at its lower edge. `fine` detail drops out when compact.
const BAND='M-100 -20H100L91 0 100 20H-100L-91 0Z';
const gilt='#e8bd62', pale='#ffe9b4', bronze='#8a5a2b', night='#0c1c26';

const art={
second_leaf:{ribbon:'#e9dfc4',edge:'#b08a4a',text:'#3a2a16',
  crest:[['M0 0V-12','none','#7d9a45',4],['M0 -8Q-28 -10 -26 -38Q-2 -36 0 -8Z','#f4c55c','#9a6a22',2],
    ['M0 -8Q26 -8 28 -30Q4 -32 0 -8Z','#a9d36f','#5c7d33',2,'late'],['M-3 -12L-20 -31M3 -11L21 -25','none','#fff6d0',1.5,'fine']],
  wing:[['M2 10Q-34 10 -54 -20','none','#c8963c',3],
    ['M-12 9Q-13 -3 -24 -6Q-23 6 -12 9ZM-26 5Q-26 -8 -38 -11Q-37 1 -26 5ZM-39 -3Q-38 -16 -49 -21Q-51 -9 -39 -3Z','#f2c763','#9a6a22',1.5],
    ['M-20 9Q-28 18 -38 12Q-30 4 -20 9ZM-34 2Q-44 10 -53 2Q-44 -5 -34 2Z','#e0ab45','#9a6a22',1.5]],
  pendant:[['M-9 2H9L6 9H-6Z',gilt,bronze,1.5],['M-2.5 9H2.5L0 26Z','#d8dfe0','#66767c',1]]},
wet_step:{ribbon:'#3f5a6b',edge:'#9db7c2',text:'#f3f7f2',
  crest:[['M-32 0V-12Q-32 -36 0 -36T32 -12V0H19V-10Q19 -23 0 -23T-19 -10V0Z','#d9c28c','#7d6231',2],
    ['M-8 -42H8L4 -21H-4Z',pale,'#a9782f',2],['M-26 -22L-15 -17M26 -22L15 -17','none','#7d6231',1.5,'fine']],
  wing:[['M-8 18L-44 -18M-44 18L-8 -18','none','#a97a45',4],
    ['M-54 -20L-42 -30 -33 -19 -45 -9ZM-19 -19L-10 -30 2 -20 -7 -9Z','#cfd8d8','#53646b',2],
    ['M-26 -9L-35 7H-17Z','#f5c64b','#5a4316',1.5],['M-26 -3V3','none','#3a2a10',2,'fine']],
  pendant:[['M0 0V5','none','#9db7c2',2],['M0 5Q11 20 0 27Q-11 20 0 5Z','#69c8ff','#1f6e9e',1.5,'drip']]},
six_seams:{ribbon:'#7a4c24',edge:gilt,text:'#fff0c9',
  marks:[['M-94 -22H94M-94 22H94','none',gilt,5,'teeth']],
  crest:[['M-28 -2Q-20 -8 -18 -24Q-16 -42 0 -42T18 -24Q20 -8 28 -2Z','#c98f3f','#5b3413',2],
    ['M0 -42L-5 -28 4 -17 -2 -2','none','#8ff0df',3],
    ['M-18 -5L-12 -34M-10 -3L-7 -38M10 -3L7 -38M18 -5L12 -34','none','#5b3413',1.5,'fine']],
  wing:[['M-6 -18Q-52 -20 -54 20','none',gilt,2.5],['M-6 -18L-36 14','none','#d9b77a',2.5,'sway'],
    ['M-44 14A8 8 0 1 1 -28 14A8 8 0 1 1 -44 14','#d79a45','#5b3413',2,'sway']],
  pendant:[['M-7 2V12Q-7 19 0 19T7 12V2M0 19V29','none','#e3e9e6',3.5,'glint']]},
one_more_place:{ribbon:'#23807b',edge:'#a8efe0',text:'#f4fffb',
  crest:[['M-32 0V-12H-21V-22H-10V-33H10V-22H21V-12H32V0Z','#cfe6dc','#2b615c',2],
    ['M-8 0V-10Q0 -21 8 -10V0Z','#0e4c50','#2b615c',1.5]],
  wing:[['M2 13Q-10 24 -20 12Q-32 20 -38 5Q-54 6 -55 -16Q-40 -24 -32 -13Q-20 -22 -12 -11Q-4 -16 2 -10Z','#f08a76','#97402f',2],
    ['M-8 8Q-12 0 -9 -7M-23 8Q-29 -1 -24 -10M-40 1Q-47 -7 -44 -15','none','#ffd3c4',1.8,'fine']],
  pendant:[['M-9 0L-11 9M9 0L11 9','none','#a8efe0',1.5],['M-14 9H14Q12 24 0 24T-14 9Z','#fff1d2','#8a6a35',2],
    ['M19 4Q24 7 21 12L18 26','none','#dfe7e4',2.5,'fine']]},
goats_share:{ribbon:'#5c3d22',edge:'#b98a4f',text:'#fff0cf',
  crest:[['M-19 0Q-28 -13 -19 -25Q-10 -12 -19 0Z','#9ccb5b','#466426',2],['M0 0Q-11 -21 0 -43Q11 -21 0 0Z','#c4de72','#466426',2],
    ['M19 0Q9 -15 17 -34Q22 -31 23 -26Q15 -24 17 -18Q21 -15 26 -18Q28 -8 19 0Z','#86b84c','#466426',2]],
  wing:[['M2 10Q-36 12 -52 -24M-14 10Q-14 -4 -21 -11M-28 6Q-30 -10 -38 -17M-41 -4L-55 0','none','#dcc096',5],
    ['M2 10Q-36 12 -52 -24','none','#8c6a3f',1.2,'fine']],
  pendant:[['M0 2L10 11 5 28 -7 25 -10 11Z','#ffab3d','#91500f',2],['M0 2L-2 14 5 28M-2 14L-10 11','none','#ffe0a1',1.3,'fine']]},
room_to_sign:{ribbon:'#f7f0de',edge:'#c8b487',text:'#26313b',
  crest:[['M-31 -4Q-36 -35 -7 -39M13 -37Q34 -30 30 -4','none','#f7f0de',11],['M-31 -4Q-36 -35 -7 -39','none','#1d2733',7],['M13 -37Q34 -30 30 -4','none','#1d2733',5],['M-7 -39L0 -41M9 -38L13 -37','none','#5b6a74',2,'fine']],
  wing:[['M0 -14H-20M-30 -20V-26','none','#9a7a45',2.5],['M-46 -18H-14V16H-46Z','#ffcf7a','#8c4a22',3,'warm'],
    ['M-35 -18V16M-25 -18V16M-46 -1H-14','none','#8c4a22',1.5,'fine'],['M-30 16V26','none','#d4563a',3]],
  pendant:[['M0 2L12 11 8 26 0 30 -8 26 -12 11Z','#e4593b','#7b2417',2,'warm'],['M0 2V30M-12 11L0 16 12 11','none','#ffd9b0',1.5]]},
ninth_tooth:{ribbon:'#44667f',edge:'#cfeaf7',text:'#f5fcff',
  crest:[['M-30 -40H30Q21 -35 19 -21Q15 -1 0 -1T-19 -21Q-21 -35 -30 -40Z','#c5edfc','#4d86a5',2],
    ['M-14 -34Q-13 -14 -5 -8','none','#ffffff',2.5,'glint']],
  wing:[['M2 14H-40Q-57 14 -53 -7Q-50 -17 -41 -13','none','#b9cbd6',4],['M-10 14V0M-29 14V0','none','#7f97a6',3],['M2 0H-38','none','#d9b276',4]],
  pendant:[['M-10 2Q0 7 10 2Q14 16 7 29Q4 18 0 18T-7 29Q-14 16 -10 2Z','#f2c05e','#8a5a20',2]]},
somebodys_laundry:{ribbon:'#2b2c33',edge:'#8a7f78',text:'#fff1dd',
  marks:[['M-84 -13h.1M-84 13h.1M84 -13h.1M84 13h.1','none','#c9c2b8',5,'fine']],
  crest:[['M-16 0V-21H16V0Z','#4b4a52','#1b1b20',2],['M-21 -21H21V-29H-21Z','#6d6a72','#1b1b20',2],
    ['M-7 -32Q-14 -38 -6 -45M7 -32Q0 -38 8 -46','none','#dfe6e8',2.5,'drift']],
  wing:[['M2 14Q-44 20 -54 -18','none','#8d95a0',5],['M-18 15V2M-38 9V-4','none','#8d95a0',3]],
  extra:[['M0 -18Q28 -8 58 -22','none','#b9a37c',2],
    ['M16 -14L24 -12Q29 -8 35 -13L43 -16 55 -5 48 2 44 -2V18H20V-1L15 4 7 -5Z','#ffffff','#97a5ad',2,'sway']],
  pendant:[['M-8 12A8 8 0 1 1 8 12A8 8 0 1 1 -8 12','#ff6a2b','#5a2412',3,'warm']]},
harbor_dues:{ribbon:'#7fb4d8',edge:'#eaf6ff',text:'#10293a',
  crest:[['M-17 -22L-22 0M17 -22L22 0M-19 -9H19','none','#9a6d3d',4],['M-26 -30H26V-21H-26Z','#d6a566','#6d4720',2]],
  wing:[['M-8 24V-28','none','#7a5a35',3.5],['M-8 -27L-55 -17 -8 -6Z','#f2795f','#8d3422',2,'sway']],
  pendant:[['M-24 1H24','none','#7a5a35',2],['M-16 1V15Q-16 20 -24 20V27H-13Q-8 26 -8 18V1Z','#fbf3df','#8b7a5c',1.8],
    ['M9 1V15Q9 20 17 20V27H6Q1 26 1 18V1Z','#e9b4a2','#8b5a4c',1.8]]},
fine_outstanding:{ribbon:'#f1e3bd',edge:'#b98f4c',text:'#3b2813',
  crest:[['M11 -30V-45H22V-30Z','#d8573f','#76251a',1.8],['M0 -3Q-15 -12 -33 -5V-29Q-15 -36 0 -26Q15 -36 33 -29V-5Q15 -12 0 -3Z','#fff6dc','#876331',2],
    ['M0 -26V-3','none','#876331',2],['M-27 -22L-7 -21M-27 -15L-7 -14M7 -21L27 -22M7 -14L27 -15','none','#b99e6b',1.2,'fine']],
  wing:[['M2 16Q-28 6 -56 -28Q-18 -22 -4 6Z','#6f8f63','#33492e',2],['M4 20L-46 -21','none','#e9e3c4',1.8]],
  pendant:[['M-13 14Q-14 2 0 2T13 14T0 28T-13 14','#b3202c','#5d0e16',2],['M-2 3L3 11 -4 17 1 27','none','#ffd98f',2.2,'glint']]},
half_a_step_behind:{ribbon:'#17141f',edge:gilt,text:'#ffeec3',
  back:[['M-94 -14H106L97 6 106 26H-94L-85 6Z',gilt,'#7b531d',1.5,'late']],
  crest:[['M-28 0A28 30 0 0 1 28 0','none',gilt,5],['M-18 -7A28 30 0 0 1 36 -7','none','#fff0bd',3,'late'],
    ['M-14 0L-15 -15 -6 -8 0 -20 6 -8 15 -15 14 0Z','#f1c45f','#7b531d',1.8]],
  wing:[['M-6 16A18 18 0 0 1 -6 -16','none',gilt,3],['M-18 24A30 30 0 0 1 -18 -24','none','#cfa14b',3],
    ['M-31 30A40 40 0 0 1 -31 -30','none','#8d6a30',2.5,'late']],
  pendant:[['M-12 20Q-9 17 -9 11Q-8 2 0 2T9 11Q9 17 12 20Z','#f1c45f','#7b531d',2],['M-9 20v-4M-6 20v-4M-3 20v-4M0 20v-4M3 20v-4M6 20v-4M9 20v-4','none','#7b531d',1,'fine'],
    ['M0 20V26','none',gilt,4]]},
cup_under_the_table:{ribbon:'#efe6ee',edge:'#c79a4b',text:'#33242f',
  crest:[['M-36 0Q-36 -39 0 -39T36 0','none','#c79a4b',6],['M-36 0Q-36 -39 0 -39T36 0','none','#fff3dc',2]],
  wing:[['M2 -12Q-28 -30 -54 -18Q-40 -8 -50 2Q-34 2 -36 16Q-18 8 2 14Z','#ef8f7d','#8f4233',2],
    ['M-2 -14V14','none',gilt,5],['M-10 0L-42 -13M-10 6L-32 9','none','#ffd8c9',1.6,'fine']],
  pendant:[['M0 0V8','none','#c79a4b',2],['M-15 32V17Q-15 7 0 7T15 17V32Z','#fdf4f6','#a07f95',2,'breathe'],
    ['M15 15Q25 18 15 26','none','#a07f95',2.5,'breathe'],['M-5 32L-1 23 -6 16','none','#5c4555',2]]},
trivet_three_foot:{ribbon:'#f3eae2',edge:'#d2ad85',text:'#38281f',
  crest:[['M-30 -6Q-6 -38 27 -21L29 -14 -28 -1Z','#fffaf4','#a98768',2],['M-20 -8Q-3 -26 18 -20','none','#ffffff',2.5,'glint']],
  wing:[['M2 -14L-45 -21 -51 0 -42 17 2 14Z','#f0e0bd','#86663a',2],['M-38 -12h.1M-42 8h.1M-8 -8h.1M-8 8h.1','none',bronze,4.5],
    ['M-32 -8L-14 -6M-33 0L-14 1M-33 8L-14 7','none','#a98a5a',1.4,'fine']],
  pendant:[['M-2 1H7L2 27H-9Z',gilt,bronze,2]]},
comfort_wax_seal:{ribbon:'#3d4653',edge:'#b8353f',text:'#fff0e6',
  band:'M-100 -20H58A15 15 0 0 0 88 -20H100L91 0 100 20H-100L-91 0Z',
  crest:[['M-32 -4L12 -31','none','#cfd6da',4],['M8 -39L27 -31 21 -20 3 -29Z','#8b98a2','#39434b',2],['M-32 -4L-37 0','none',pale,2]],
  wing:[['M2 0Q-14 -22 -28 0T-56 0M2 0Q-14 22 -28 0T-56 0','none','#cda978',5],['M-28 -9V9','none','#8d6b41',5]],
  pendant:[['M-14 15Q-14 2 0 2T14 15T0 29T-14 15','#8d1f2b','#4a0c14',2],['M-6 11Q0 5 7 10','none','#ff9a5c',2.5,'warm']]}
};
export const ornamentIds=Object.keys(art);

const caps={
thimble:[['M-6 -9L-5 -20Q0 -23 5 -20L7 -11Z','#cfd8dc','#5c6a72',1.3],['M-3 -13h.1M1 -14h.1M-3 -17h.1M1 -18h.1','none','#5c6a72',1.6]],
acorn_cap:[['M-10 -8Q-10 -19 1 -19T11 -10Q0 -5 -10 -8Z','#8f5f31','#4a2c12',1.3],['M1 -19Q2 -23 5 -24','none','#4a2c12',2]],
cork:[['M-7 -9L-5 -20H6L8 -11Z','#cf9f66','#73491f',1.3],['M-3 -16h.1M2 -13h.1M3 -18h.1','none','#73491f',1.6]],
teapot_lid:[['M-12 -8Q0 -21 13 -10Q1 -5 -12 -8Z','#f7fbff','#3f6f9c',1.4],['M-7 -11Q1 -16 8 -12','none','#4b8ac0',1.6],['M-1.5 -19A2.5 2.5 0 1 1 3.5 -19A2.5 2.5 0 1 1 -1.5 -19','#4b8ac0','#274b6b',1]],
captains_mustache:[['M0 -9Q-5 -16 -11 -12Q-16 -10 -18 -15Q-18 -4 -8 -4Q-2 -5 0 -9Q4 -15 10 -13Q15 -12 17 -17Q18 -7 9 -6Q3 -5 0 -9Z','#5a3a22','#26150a',1.2]]
};
export const hatIds=Object.keys(caps);

function group(shapes,transform) {
  const g=svg('g',{transform});
  for(const [d,fill,stroke='none',width=0,cls] of shapes) {
    g.append(svg('path',{d,fill,stroke,'stroke-width':width,'stroke-linecap':'round','stroke-linejoin':'round',...cls?{class:cls}:{}}));
  }
  return g;
}

/** Five pieces: ribbon, crest, left wing, right wing, pendant. */
export function ornament(id) {
  const o=art[id];
  if(!o) return;
  const frame=svg('svg',{viewBox:'-162 -68 324 124',class:'ornament','aria-hidden':'true','data-ornament':id});
  const piece=(name,shapes,transform)=>{
    const g=group(shapes,transform);
    g.setAttribute('data-piece',name);
    frame.append(g);
  };
  piece('left-wing',o.wing,'translate(-100 0)');
  piece('right-wing',o.wing,'translate(100 0) scale(-1 1)');
  if(o.extra) frame.append(group(o.extra,'translate(100 0)'));
  piece('crest',o.crest,'translate(0 -20)');
  piece('pendant',o.pendant,'translate(0 20)');
  piece('ribbon',[...o.back ?? [],[o.band ?? BAND,o.ribbon,o.edge,3],
    ['M-86 -14H50M-86 14H86','none',o.edge,1,'fine'],...o.marks ?? []],'translate(0 0)');
  return frame;
}

// Feet stand on y=17. The saucer lid tips, two glints look out from under it.
const trivetBody=[['M-7 11V17M0 12V17M7 11V17','none','#c59a62',4],
  ['M-12 -3Q-11 13 -6 13H6Q11 13 12 -3Z','#fdf5ec','#9f7d62',1.5],['M-8 1Q-7 9 -4 11','none','#ffffff',2],
  ['M-12 -4L12 -7 12 1Q0 6 -12 2Z','#171219'],['M-4 1.5h.1M5 .5h.1','none','#d9fff6',2.8],
  ['M-16 -4Q-2 -17 15 -9L16 -6 -15 -1Z','#f7e8da','#9f7d62',1.5]];

/** Trivet alone, for the wardrobe and the dossier. */
export function trivet(hat) {
  const frame=svg('svg',{viewBox:'-20 -26 40 46',class:'trivet','aria-hidden':'true',...caps[hat]?{'data-hat':hat}:{}});
  frame.append(group([...trivetBody,...caps[hat] ?? []],'translate(0 0)'));
  return frame;
}

/** The success chest. A brass tack holds the lid until Trivet has turned up. */
export function chestArt({open,companion,hat}) {
  const frame=svg('svg',{viewBox:'0 -9 76 70',class:'chest-art','aria-hidden':'true','data-prop':open?companion?'trivet':'tack':'none'});
  if(open) frame.append(group([['M11 32L66 15V32Z','#ffcf6b'],['M20 32L58 22V32Z','#fff3c4']],'translate(0 0)'));
  frame.append(
    group([['M8 32H68V56Q68 59 65 59H11Q8 59 8 56Z','#1d5557',gilt,2.5],['M20 32V59M56 32V59','none',bronze,5],
      ['M31 32H45V44Q38 50 31 44Z','#f1c45f',bronze,2],['M38 37V42','none',night,3]],'translate(0 0)'),
    group([['M6 32V23Q6 11 18 11H58Q70 11 70 23V32Z','#28706c',gilt,2.5],['M20 32V11M56 32V11','none',bronze,5],
      ['M11 22Q12 15 19 15','none','#8ce7d6',2]],open?'rotate(-17 7 32)':'rotate(0)'));
  if(open && companion) {
    const held=group([...trivetBody,...caps[hat] ?? []],'translate(57 20) scale(.72)');
    held.setAttribute('class','trivet');
    if(caps[hat]) held.setAttribute('data-hat',hat);
    frame.append(held);
  } else if(open) frame.append(group([['M52 13H64L62 17H54Z',gilt,bronze,1.5],['M57 17H59L58 32Z','#d8dfe0','#66767c',1]],'translate(0 0)'));
  return frame;
}

/** Name and title inside the ribbon. Unknown or absent ornaments keep plain text. */
export function nameplate({ornament:id,name,title,hat}) {
  const plate=node('span','','worn-plate'), frame=ornament(id);
  if(frame) {
    plate.dataset.ornament=id;
    plate.style.setProperty('--plate-ink',art[id].text);
    plate.append(frame);
  }
  const words=node('span','','nameplate-text');
  words.append(node('b',name));
  if(title) words.append(node('small',title));
  plate.append(words);
  if(caps[hat]) plate.append(trivet(hat));
  return plate;
}

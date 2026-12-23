// Vector engravings shared by the register, cartography and deck.
const paths={
sun:'M12 1L14 9 23 12 14 15 12 23 10 15 1 12 10 9Z M5 5L8 7 M19 5L16 7 M5 19L8 17 M19 19L16 17 M12 9L14 12 12 15 10 12Z',
cup:'M6 3H18V8C18 18 6 18 6 8Z M6 5H2Q2 12 8 12M18 5H22Q22 12 16 12M12 16V19M8 19H16L18 22H6Z M12 6V11 M10 8H14',
map:'M2 5L9 2 15 5 22 2V19L15 22 9 19 2 22Z M9 2V19 M15 5V22 M5 10L7 9 M17 14L20 12',
chat:'M3 5Q3 3 6 3H18Q21 3 21 6V14Q21 17 18 17H12L6 22V17H5Q3 17 3 14Z M7 8H17 M7 12H14',
book:'M12 6Q7 2 2 4V19Q7 17 12 21Q17 17 22 19V4Q17 2 12 6V21M6 8L9 9 M15 9L18 8',
monster:'M5 10L2 4 9 7 12 4 15 7 22 4 19 10 20 15 12 22 4 15Z M7 12L10 14 M17 12L14 14 M10 18H14',
dungeon:'M3 21V7L12 2 21 7V21H16V15A4 4 0 0 0 8 15V21Z M11 7H13 M3 11H6M18 11H21',
work:'M4 5L8 2 16 9 12 13Z M14 11L17 8 21 12 18 15Z M10 12L2 20 5 23 13 14 M4 8L8 4',
npc:'M16 7A4 4 0 1 1 8 7A4 4 0 1 1 16 7 M4 21V18Q4 14 12 14Q20 14 20 18V21Z',
quest:'M12 1L15 9 23 9 17 14 19 22 12 17 5 22 7 14 1 9 9 9Z',
place:'M5 22V3L19 7 5 12 M2 22H8',
way:'M12 1L18 8 12 18 6 8Z M12 5V12 M6 15L2 19 12 23 22 19 18 15',
check:'M4 12L10 18 21 6',right:'M8 4L16 12 8 20',pin:'M12 22Q4 13 4 9A8 8 0 1 1 20 9Q20 13 12 22Z M15 9A3 3 0 1 1 9 9A3 3 0 1 1 15 9',
aim:'M20 12A8 8 0 1 1 4 12A8 8 0 1 1 20 12 M12 1V7 M12 17V23 M1 12H7 M17 12H23',
swords:'M3 2L6 2 17 15 15 17 3 5Z M21 2L18 2 7 15 9 17 21 5Z M4 14L10 20 M20 14L14 20 M7 18L3 22 M17 18L21 22',
filter:'M2 7H6 M10 7H22 M2 17H14 M18 17H22 M6 5H10V9H6Z M14 15H18V19H14Z',
xp:'M12 2L22 7 12 13 2 7Z M3 12L12 17 21 12 M3 17L12 22 21 17',
coin:'M22 12A10 10 0 1 1 2 12A10 10 0 1 1 22 12 M12 5L14 10 19 12 14 14 12 19 10 14 5 12 10 10Z',
arrow:'M12 1L21 22 12 17 3 22Z',play:'M6 3L21 12 6 21Z',stop:'M5 5H19V19H5Z',
repeat:'M3 4V10H9M3 10A9 9 0 1 1 4 17',close:'M5 5L19 19M19 5L5 19',lock:'M5 10H19V21H5Z M8 10V7A4 4 0 0 1 16 7V10 M12 14V17'
};

export function svg(tag, attrs, text) {
  const part = document.createElementNS('http://www.w3.org/2000/svg',tag);
  for(const [key,value] of Object.entries(attrs)) part.setAttribute(key,value);
  if(text!==undefined) part.textContent=text;
  return part;
}
export function engraving(key) {
  const icon=svg('svg',{viewBox:'0 0 24 24',class:'engraving','aria-hidden':true});
  icon.append(svg('path',{d:paths[key]}));
  return icon;
}
export function withMark(element,key) {
  element.prepend(engraving(key));
  return element;
}

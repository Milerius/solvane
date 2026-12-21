export function icon(name,style) {
  const ns='http://www.w3.org/2000/svg';
  const svg=document.createElementNS(ns,'svg'), use=document.createElementNS(ns,'use');
  svg.setAttribute('aria-hidden','true');
  if(style) svg.setAttribute('class',style);
  use.setAttribute('href','#atelier-'+name);
  svg.append(use);
  return svg;
}

export function tip(el,label) {
  el.title=label;
  el.setAttribute('aria-label',label);
  return el;
}

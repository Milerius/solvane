import { createVoices } from '../audio/voices.js?v=32';
import { bus, fighting, get, inWorld, node, sessionState } from '../state.js?v=32';

const syllables = (text,locale) => {
  if (!Intl.Segmenter) return Array.from(text);
  return Array.from(new Intl.Segmenter(locale,{granularity:'grapheme'}).segment(text),part=>part.segment);
};

export function castActor(site,voice) {
  if (site !== 20) return site;
  return {bridge_keeper:20,bellkeeper:20,tide_cantor:21,root_warden:22}[voice] ?? 255;
}

export function speechPlayer(game, audio, visit) {
  const voices = createVoices(game,audio);
  let current, mode='voice', speed=32, auto=false, playback;
  const valid = beat => beat && current===beat && beat.dialog.open && inWorld() && !fighting()
    && beat.visit===visit() && beat.character===sessionState.character?.char_id && game.online()
    && beat.space===game.space();
  function reveal() {
    if (!current || current.shown>=current.glyphs.length) return false;
    current.shown = current.glyphs.length;
    current.caption.textContent = current.text;
    return true;
  }
  function stop(keep=false) {
    if (!current) return;
    reveal();
    current.paused = true;
    if(current.aperture!==0) current.meter.style.setProperty('--aperture','0');
    current.aperture=0;
    current.status.textContent = 'Replay Voice';
    if (!keep) current = null;
    voices.stop();
  }
  function play() {
    if (!valid(current) || document.hidden) return;
    const beat = current;
    beat.started = performance.now();
    beat.shown = 0;
    beat.doneAt = undefined;
    beat.paused = false;
    // Keep unrevealed graphemes in the line box. The caption and its
    // controls stay still while the reader catches up.
    beat.rest.textContent = beat.text;
    beat.caption.replaceChildren(beat.rest);
    if (!speed || globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches) reveal();
    const style = mode==='voice' && get('language').value!=='en' ? 'chimes':mode;
    playback = {done:false};
    beat.status.textContent = 'Replay Voice';
    void voices.play({...beat,style}).catch(()=>{ if (current===beat) stop(true); });
  }
  function advance() {
    if (!valid(current) || reveal()) return;
    if (current.next) current.next();
    else current.choice.focus();
  }
  function line({site,voice,text,greeting=false,next}) {
    stop();
    const prefix = greeting ? 'npc' : 'quest';
    const el = key => get(prefix+'-'+key);
    const dialog = el('modal'), caption = el(greeting?'dialogue':'line'), choice = el(greeting?'close':'action');
    current = {dialog,caption,choice,voice,text,next,greeting,rest:node('span','','speech-pending'),id:castActor(site,voice),meter:el('wave'),
      character:sessionState.character.char_id,visit:visit(),space:game.space(),status:el('replay'),
      glyphs:syllables(text,get('language').value)};
    el('accessible').textContent = text;
    el('voice').value = mode;
    el('pace').value = String(speed);
    el('auto').hidden = !next;
    el('auto').setAttribute('aria-pressed',String(auto));
    el('auto').onclick = () => {
      auto = !auto;
      el('auto').setAttribute('aria-pressed',String(auto));
    };
    el('replay').onclick = play;
    el('voice').onchange = e=>{ mode=e.target.value; play(); };
    el('pace').onchange = e=>{ speed=Number(e.target.value); if(!speed) reveal(); };
    caption.onclick = advance;
    el('advance').onclick = advance;
    play();
  }
  // Audio and subtitle updates are separate frame jobs. A broken pose
  // upload must not hide a reply or prevent a keyboard exit.
  function frame() {
    if (!current) return;
    if (!valid(current)) {
      const dialog = current.dialog;
      if (dialog.open) dialog.close();
      stop();
      return;
    }
    if (!current.paused) playback = voices.frame();
  }
  function captions(time) {
    const beat = current;
    if (!beat || beat.paused) return;
    if (beat.shown < beat.glyphs.length) {
      const count = speed ? Math.ceil((time-beat.started)*speed/1000) : beat.glyphs.length;
      if (count>beat.shown) {
        beat.shown = Math.min(count,beat.glyphs.length);
        beat.rest.textContent = beat.glyphs.slice(beat.shown).join('');
        beat.caption.replaceChildren(beat.glyphs.slice(0,beat.shown).join(''),beat.rest);
      }
    }
    const aperture=playback.open || 0;
    if(beat.aperture!==aperture) {
      beat.meter.style.setProperty('--aperture',String(aperture));
      beat.aperture=aperture;
    }
    const label = playback.done ? 'Replay Voice' : (playback.mode || 'Voice') + ' · Replay';
    if (beat.status.textContent !== label) beat.status.textContent = label;
    if (!auto || !beat.next || beat.shown<beat.glyphs.length || !playback.done) return;
    beat.doneAt ??= time;
    if (time-beat.doneAt>=700 && valid(beat)) beat.next();
  }
  function keyboard(e) {
    if (!current?.dialog.open || !(e.code==='Space' || e.key===' ')) return false;
    if (e.target?.matches?.('select')) return false;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (!e.repeat && !e.isComposing) advance();
    return true;
  }
  document.addEventListener?.('visibilitychange',()=>{ if (document.hidden) stop(true); });
  window.addEventListener('pagehide',()=>stop(true));
  get('language').addEventListener('change',()=>stop(true));
  bus.on('ZoneChanged',()=>{ if (current && !valid(current)) {current.dialog.close();stop();} });
  return {line,stop,keyboard,frame,captions};
}

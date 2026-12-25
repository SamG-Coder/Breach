// A week as text: to take along, or to bring in.
import { esc, make } from '../parts.js';
import { pack, unpack } from '../saves.js';

export default function code(ui, { save, done }) {
  const out = !!save;
  const { sound } = ui.app;
  const el = make('ask', `<div class="white slip"><h3>${out ? `${esc(save.name ?? 'This week')}, to take along` : 'Bring a week in'}</h3><p>${out ? 'All of it, as one long word. Keep it anywhere and paste it into any browser. The photo stays here.' : 'Paste the code. It begins with BREACH.'}</p><textarea class="scroll" spellcheck="false" autofocus aria-label="Code" ${out ? 'readonly' : ''}></textarea><p class="word" aria-live="polite"></p><div class="two"><button class="btn" data-no>${out ? 'Done' : 'Leave it'}</button><button class="btn" data-yes>${out ? 'Copy' : 'Hang it up'}</button></div></div>`);
  const area = el.querySelector('textarea');
  const word = el.querySelector('.word');
  if (out) area.value = pack(save);
  el.querySelector('[data-no]').onclick = () => {
    sound.play('next');
    ui.close();
  };
  el.querySelector('[data-yes]').onclick = async () => {
    if (out) {
      area.select();
      let ok = false;
      try {
        await navigator.clipboard.writeText(area.value);
        ok = true;
      } catch {
        ok = document.execCommand?.('copy');
      }
      word.textContent = ok ? 'Copied.' : `The browser would not copy it. It is selected: press ${/Mac/.test(navigator.platform) ? '\u2318' : 'Ctrl+'}C.`;
      return sound.play(ok ? 'stamp_kept' : 'deny');
    }
    const s = unpack(area.value.trim());
    if (!s) {
      word.textContent = area.value.trim() ? 'That is no code, or a piece of it is missing.' : 'There is nothing there yet.';
      return sound.play('deny');
    }
    ui.close();
    sound.play('stamp_kept');
    done(s);
  };
  return { el, over: true, writes: true };
}

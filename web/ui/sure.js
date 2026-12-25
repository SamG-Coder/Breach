// Asks before something is lost. Both answers are the same size, and the harmless one comes first.
import { esc, make } from '../parts.js';

export default function sure(ui, { title, text, yes, no = 'Leave it', go }) {
  const el = make('ask', `<div class="white slip"><h3>${esc(title)}</h3><p>${esc(text)}</p><div class="two"><button class="btn" data-no autofocus>${esc(no)}</button><button class="btn" data-yes>${esc(yes)}</button></div></div>`);
  el.querySelector('[data-no]').onclick = () => {
    ui.app.sound.play('next');
    ui.close();
  };
  el.querySelector('[data-yes]').onclick = () => {
    ui.app.sound.play('pick', 0.7);
    ui.close();
    go();
  };
  return { el, over: true };
}

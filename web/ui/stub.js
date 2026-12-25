// A sheet of paper where a window will be. Enter takes the shortest way through it.
import { esc, feet, make } from '../parts.js';

export function stub(ui, name, title, way) {
  const el = make('stub', `<div class="white"><h2>${esc(title)}</h2><p>This one is still being built.</p><button class="btn">Go on</button>${feet(['Enter', 'A', 'Go on'])}</div>`);
  el.querySelector('button').onclick = () => way.forEach((w) => ui.ask(w));
  return { el };
}

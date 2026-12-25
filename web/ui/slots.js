// A free half hour, and one thing to do with it. Whoever has something to offer has left a card: their face as Nell
// draws it, what they say in their own hand, and on a yellow flag what it does tonight. That flag is the very one that
// later sticks to the edge of the night.
import { face } from '../faces.js';
import { hand, writes } from '../hand.js';
import { fixed, touched } from '../keys.js';
import { clip, loop, tape } from '../paper.js';
import { attr, esc, feet, lean, make, shut } from '../parts.js';

export default function slots(ui) {
  const { app } = ui;
  const d = ui.ask('slots');
  if (!d?.rows?.length) return null;
  const el = make('offers', `<div class="in"><header><h2>${esc(d.title)}</h2>${d.x ? `<p>${lean(d.x)}</p>` : ''}${shut}</header><div class="cards n${d.rows.length}"></div><footer>${feet(['Enter', 'A', 'That one'], ['Esc', 'B', 'Later'])}</footer></div>`);
  const box = el.querySelector('.cards');
  box.innerHTML = d.rows
    .map(
      (r, i) => `<button class="offer-card" data-pick="${attr(r.k)}">${clip()}<span class="who-"><i class="key">${fixed(String(i + 1))}</i>${face(r.who, r.n)}<span class="nm">${tape(r.n)}${loop}</span></span>
        <span class="says ${writes(r.who) ? '' : 'printed'}">${writes(r.who) ? hand(r.t, r.who) : lean(r.t)}</span>${r.tonight ? `<span class="tonight"><b>Tonight</b>${lean(r.tonight)}</span>` : ''}</button>`
    )
    .join('');
  const all = [...box.children];
  let gone = false;
  const pick = (b) => {
    if (gone || !b) return;
    if (ui.ask(`slots pick ${b.dataset.pick}`) === false) return void app.sound.play('deny', 0.6);
    gone = true;
    el.classList.add('picked');
    b.classList.add('mine');
    app.sound.play('pen_stroke', 0.8);
  };
  let last = null;
  for (const b of all) {
    b.addEventListener('pointerdown', () => (last = document.activeElement));
    b.addEventListener('click', () => (touched() && last !== b ? b.focus() : pick(b)));
  }
  app.sound.play('paper', 0.6);
  return {
    el,
    slow: 420,
    key(e) {
      const n = +(/^(Digit|Numpad)([1-9])$/.exec(e.code)?.[2] ?? 0);
      if (!n) return false;
      const b = all[n - 1];
      if (b === document.activeElement) pick(b);
      else b?.focus();
      return true;
    },
  };
}

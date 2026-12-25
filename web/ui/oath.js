// An oath. When a word has been broken it hangs in the air for as long as one may think, on the very spot where a
// contract lies on the desk by day, and it is stamped with the same key. Without a call it can only be read.
import { drawn, face } from '../faces.js';
import { hand } from '../hand.js';
import { touched } from '../keys.js';
import { deed, stamp } from '../paper.js';
import { feet, make, shut, text, vary } from '../parts.js';

/** What cannot have been it: done with, known to be harmless, or not there. */
const DONE = new Set(['broken', 'cracked', 'harmless', 'torn']);

export default function oath(ui) {
  const { app } = ui;
  const d = ui.ask('oath');
  if (!d) return null;
  const asks = !!d.call;
  const open = (c) => asks && !DONE.has(c.s);
  const sheet = deed({ kind: 'oath', title: d.n, sub: d.by ? `Sworn by ${d.by}` : '', clauses: d.clauses, pick: asks });
  const known = d.clauses.filter((c) => c.t).length;
  const aside = asks
    ? `<div class="thinks" data-stamps><div class="round big" aria-hidden="true"><svg viewBox="-50 -50 100 100"><circle r="44"/><circle class="left" r="44" pathLength="1"/></svg><b></b></div><h2>Which one<br>has just been broken?</h2>${d.hint ? `<p class="hint">${hand(d.hint)}</p>` : ''}${touched() ? '<p class="how">Tap a clause, and again to stamp it.</p>' : feet(['F', 'RB', 'Stamp it'], ['Esc', 'B', 'Let it pass'])}</div>`
    : `<div class="reads">${drawn(d.who) ? face(d.who, d.by) : ''}<p>${known < d.clauses.length ? `${known} of ${d.clauses.length} clauses known.` : 'Every clause is known.'}</p>${d.hint ? `<p class="hint">${hand(d.hint)}</p>` : ''}${feet(['Esc', 'B', 'Enough'])}</div>`;
  const el = make(`hangs ${asks ? 'calls' : ''}`, `<div class="table"></div>${asks ? '' : shut}`);
  const table = el.firstElementChild;
  table.append(sheet);
  table.insertAdjacentHTML('beforeend', aside);
  const picks = [...sheet.querySelectorAll('[data-clause]')];
  for (const [i, b] of picks.entries()) {
    b.disabled = !open(d.clauses[i]);
    // Where the stamp would come down.
    if (!b.disabled) b.insertAdjacentHTML('beforeend', `<span class="ghost" aria-hidden="true">${stamp('Breach')}</span>`);
  }

  let gone = false;
  /** Down it comes. What follows is an event of the core: `breach`, or `overruled`. */
  const call = (b) => {
    if (gone || !b || b.disabled) return b && app.sound.play('deny', 0.6);
    gone = true;
    b.classList.add('struck');
    app.sound.play('stamp', 0.9);
    ui.ask(`oath call ${b.dataset.clause}`);
  };
  let last = null;
  for (const b of picks) {
    b.addEventListener('pointerdown', () => (last = document.activeElement));
    b.addEventListener('click', () => {
      // A finger covers what it touches, so its first tap only points.
      if (touched() && last !== b) return b.focus();
      call(b);
    });
  }
  const [ring, number] = [el.querySelector('.round'), el.querySelector('.round b')];
  let left = d.call?.left ?? 0;
  let since = 0;
  const count = () => {
    vary(ring, '--v', Math.max(0, left / (d.call.of || 1)));
    text(number, Math.max(0, Math.ceil(left)));
    ring.classList.toggle('late', left < 3.2);
  };
  if (asks) {
    count();
    app.sound.play('call_open', 0.8);
  } else app.sound.play('unfold', 0.6);
  return {
    el,
    slow: 260,
    focus: () => (asks ? picks.find((b) => !b.disabled)?.focus() : ui.first(el)),
    step(dt) {
      if (!asks || gone) return;
      const was = Math.ceil(left);
      left -= dt;
      since += dt;
      // The core has the clock; this one only runs smoothly in between.
      if (since > 0.4) {
        since = 0;
        left = ui.ask('oath')?.call?.left ?? left;
      }
      if (Math.ceil(left) < was && left < 3.2 && left > 0) app.sound.play('tick', 0.7);
      count();
    },
    key(e, act) {
      const n = +(/^(Digit|Numpad)([1-9])$/.exec(e.code)?.[2] ?? 0);
      if (n && asks) {
        const b = picks.find((x) => +x.dataset.clause === n);
        if (!b || b.disabled) app.sound.play('deny', 0.5);
        else b.focus();
        return true;
      }
      if (asks && act === 'call' && !e.repeat) {
        const b = document.activeElement?.closest?.('[data-clause]');
        if (b) call(b);
        else picks.find((x) => !x.disabled)?.focus();
        return true;
      }
      return false;
    },
  };
}

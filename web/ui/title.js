// The title: the dark of curtain.js, standing open, with the word across it. Below the word stands how many of
// the six have been relieved, and in the dark on the left what one can do about it.
import { attr, esc, make } from '../parts.js';
import { handheld } from '../keys.js';
import { ago } from '../saves.js';

export default function title(ui) {
  const { app } = ui;
  const last = app.saves.latest();
  const save = app.saves.get(last);
  const many = app.saves.all().filter(Boolean).length;
  const el = make('title');
  const row = (go, name, small = '') => `<button data-go="${go}">${name}${small ? `<small>${small}</small>` : ''}</button>`;
  el.innerHTML = `<h1 class="sr">Breach</h1>
    <div class="under"><p class="six" aria-live="polite"></p>
      <nav class="list">
        ${save ? row('on', 'Continue', `${esc(save.quest || save.day || '')}${save.when ? `, ${esc(ago(save.when))}` : ''}`) : ''}
        ${row('new', save ? 'New week' : 'New game')}
        ${many ? row('weeks', 'Weeks') : ''}
        ${row('settings', 'Settings')}
        ${row('credits', 'Credits')}
      </nav></div>
    <div class="aside"><p class="name">I Read the Terms<br>and Conditions and Now<br>the Last Boss Wants a Word</p><p class="line">By day you file them. By night you fight them.</p></div>
    <p class="foot">${handheld ? 'Best with sound' : 'Best with sound, and at home with a gamepad'}</p>`;
  const go = {
    on: () => app.resume(last),
    new: () => {
      const free = app.saves.free();
      if (free >= 0) app.begin(free);
      else ui.show('saves', 'new');
    },
    weeks: () => ui.show('saves', 'load'),
    settings: () => ui.show('settings'),
    credits: () => ui.show('credits'),
  };
  el.addEventListener('click', (e) => {
    const b = e.target.closest('[data-go]');
    if (!b) return;
    app.sound.play('pick');
    go[b.dataset.go]();
  });
  const six = el.querySelector('.six');
  let known = -1;
  return {
    el,
    stay: true,
    step(dt, h) {
      const n = h.relieved ?? 0;
      if (n === known) return;
      known = n;
      six.innerHTML = `<b>${n}</b> of <b>6</b> relieved<span aria-hidden="true">${Array.from({ length: 6 }, (_, i) => `<i class="${i < n ? 'on' : ''}"></i>`).join('')}</span>`;
      six.setAttribute('aria-label', attr(`${n} of 6 relieved`));
    },
  };
}

// Three pegs, and on each of them a lanyard with somebody's badge: the weeks that are kept in this browser. The same
// three pegs are asked for a place when a new week begins and none of them is free.
import { face, photo } from '../faces.js';
import { attr, esc, feet, make, shut } from '../parts.js';
import { ago, lasted } from '../saves.js';

/** The ribbon: up over the peg, and down again on the other side, into a clip. */
const strap = (on) => `<svg class="strap ${on ? '' : 'spare'}" viewBox="0 0 120 200" preserveAspectRatio="none" aria-hidden="true"><path class="behind" d="M66-4C84 60 82 130 63 192L55 192C70 130 72 60 56-4Z"/><path class="front" d="M54-4C36 60 38 130 57 192L66 192C49 130 48 60 65-4Z"/></svg><i class="hook"></i>`;
const who = (s) => s.name ?? s.handle ?? 'Somebody';

export default function saves(ui, mode) {
  const { app } = ui;
  const fresh = mode === 'new';
  const el = make('weeks', `<header><h2>${fresh ? 'All pegs are taken. Whose may it be?' : 'Your weeks'}</h2>${shut}</header><div class="pegs"></div><footer><span></span>${feet(['Enter', 'A', 'Choose'], ['Esc', 'B', 'Back'])}</footer>`);
  const box = el.querySelector('.pegs');
  el.querySelector('footer span').textContent = 'They live in this browser. A code takes one along to any other.';
  const card = (s, i) => {
    // Each badge has its own photo, and the drawing only if there is none.
    const url = s && app.saves.photo(i);
    const pic = url ? `<span class="face photo"><img src="${attr(url)}" alt=""></span>` : face('nobody', '?');
    if (!s)
      return `<div class="peg spare">${strap(false)}<button class="pass" ${fresh ? `data-go="${i}"` : 'data-paste="' + i + '"'}><i class="slot"></i><b>${fresh ? 'Free' : 'Nobody yet'}</b><span>${fresh ? 'Hang it here' : 'Bring one in with its code'}</span></button><div class="more"></div></div>`;
    return `<div class="peg">${strap(true)}<button class="pass" data-go="${i}"><i class="slot"></i>${pic}<h3>${esc(who(s))}</h3><p class="known">${s.handle ? esc(s.handle) : 'Breach Notices'}${s.lvl ? `, level ${esc(s.lvl)}` : ''}</p>
      <dl><dt>${esc(s.quest || s.day || 'Monday')}</dt><dd>${s.at ? `${esc(s.at)}<br>` : ''}${s.secs ? `${lasted(s.secs)}, ` : ''}${s.when ? esc(ago(s.when)) : ''}</dd></dl><em>${fresh ? 'Replace' : 'Go on'}</em></button>
      <div class="more"><button data-copy="${i}">Take along</button><button data-drop="${i}">Throw away</button></div></div>`;
  };
  const draw = () => (box.innerHTML = app.saves.all().map(card).join(''));
  draw();
  el.addEventListener('click', (e) => {
    const d = e.target.closest('button')?.dataset;
    if (!d || 'shut' in d) return;
    app.sound.play('pick', 0.6);
    if (d.go) {
      const i = +d.go;
      const s = app.saves.get(i);
      if (!fresh) return app.resume(i);
      if (!s) return app.begin(i);
      ui.show('sure', { title: `Take ${who(s)} off the peg?`, text: `That week is gone as soon as the new one is kept for the first time.${s.lvl ? ` It had got as far as level ${s.lvl}.` : ''}`, yes: 'Take it off', go: () => app.begin(i) });
    } else if (d.copy) ui.show('code', { save: app.saves.get(+d.copy) });
    else if (d.paste) {
      ui.show('code', {
        done: (s) => {
          app.saves.put(s.text, { ...s.more, when: Date.now() }, +d.paste);
          app.saves.dropPhoto(+d.paste);
          draw();
          ui.first(el);
        },
      });
    } else if (d.drop) {
      const s = app.saves.get(+d.drop);
      const go = () => {
        app.saves.drop(+d.drop);
        photo('you', null);
        draw();
        ui.first(el);
      };
      ui.show('sure', { title: `Throw ${who(s)}\u2019s week away?`, text: 'There is no way back, unless you have taken it along as a code.', yes: 'Throw it away', go });
    }
  });
  return { el, focus: () => (box.querySelector(`[data-go="${app.saves.latest()}"]`) ?? box.querySelector('button')).focus() };
}

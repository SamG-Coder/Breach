// Anything one can read: a letter, a file, the terms of service, what is painted on a board, a visiting card, a
// note, a poster, an oath, the register. Each of them is a thing with a look of its own, and nothing around it.
import { hand, writes } from '../hand.js';
import { icon } from '../icons.js';
import { word } from '../letters.js';
import { clip, deed, ragged, seal, signature, stamp } from '../paper.js';
import { attr, esc, feet, lean, make, roman, shut } from '../parts.js';
import { clipping } from './phone.js';

const paras = (d) => (d.body ?? []).map((t) => `<p>${lean(t)}</p>`).join('');
const signed = (d) => (d.sign ? `<div class="sig">${signature(d.sign)}<span>${esc(d.sign)}</span></div>` : '');
/** Small print. Nobody will ever read it, which is why it is worth it. */
const SMALL = [
  '12.1 The sky is provided as it is. 12.2 Weather is a feature. 12.3 So is the absence of weather.',
  '13.4 Swords remain the property of whoever is holding them.',
  '14.0 This section has been left empty on purpose, except for this sentence.',
  '15.2 You may climb anything that you can climb. 15.3 The same applies to falling off.',
  '17.3 The moon may not be resold, sublet, or described as yours in conversation.',
  '18.8 Whoever is folded is folded at their own risk.',
  '19.2 Birds are not customer service. 19.3 Neither is the man at the bridge.',
  '21.1 Any resemblance to a door is a door.',
  '22.7 Oaths sworn in this world are binding in this world, and are kept by the person who swore them, for as long as it says there, and where it does not say, for good.',
  '23.3 If you can read this you are doing better than our lawyers.',
  '24.5 Players who wait in a queue agree to have been in a queue.',
  '26.9 Falling is free of charge. Landing is described elsewhere.',
  '27.1 Paper cuts are not covered. 27.2 Nothing is covered. 27.3 Please dress warmly.',
  '29.6 Lamps are lit by staff. Do not thank him. He is working.',
  '30.0 The number of ways to win is six. The number of times it has happened is nought. We are very proud of it.',
  '31.4 Loot is not a personality.',
  '33.3 All complaints must be handed in before the bell. 33.4 The bell is under maintenance.',
  '35.8 By closing your eyes you agree to open them again.',
  '36.2 Anybody you meet may be somebody you know. We accept no liability for this.',
  '38.1 Nothing in these terms promises an ending. 38.2 Nothing in these terms says that there is none.',
  '39.9 This page was longer.',
  '42.6 The wind has the right of way. 42.7 The scenery is load-bearing.',
  '43.1 You are now past the part that anybody checks.',
  '44.4 Kindness is not a bug and will not be fixed.',
  '45.2 Tallowgate may change these terms at any time, and does.',
  '47.0 Persons under oath are asked to stay where they are.',
  '48.5 If something looks at you, it has been told to. If it looks away, please report it.',
  '49.3 Maps are drawn with care and without responsibility.',
  '51.7 Goodbye is not a command and has no effect.',
  '52.2 Signed for and on behalf of nobody in particular.',
];
const rush = (from, n) => `<div class="rush">${Array.from({ length: n }, (_, i) => `<p>\u00a7 ${SMALL[(from + i) % SMALL.length]}</p>`).join('')}</div>`;
/** "1. None shall pass…" is a clause, and one that does not end was torn. */
const clauses = (body) => {
  const all = body.map((t) => /^(\d+)\.\s*(.*)$/.exec(t)).filter(Boolean).map((m) => ({ n: +m[1], t: m[2], s: 'known' }));
  const last = all.at(-1);
  if (last && !/[.!?\u201d]$/.test(last.t.trim())) last.s = 'torn';
  return all;
};

/** What each kind looks like. */
const SKINS = {
  letter: (d) => `<article class="white sheet- letter"><h2>${esc(d.title)}</h2>${paras(d)}${signed(d)}</article>`,
  file: (d) => `<article class="folder"><span class="tab">${esc(d.title)}</span><div class="back-"></div><div class="white sheet-">${clip()}<h2>${esc(d.title)}</h2>${paras(d)}${signed(d)}<div class="mark">${stamp('Filed', 'grey')}</div></div></article>`,
  terms: (d) => `<article class="terms">${rush(15, 66)}<div class="here"><h2>${esc(d.title)}</h2>${paras(d)}${signed(d)}<div class="box-"></div></div>${rush(21, 24)}</article>`,
  board: (d) => `<article class="plank"><i class="nail"></i><i class="nail"></i><i class="nail"></i><i class="nail"></i><h2>${esc(d.title)}</h2>${paras(d)}${d.sign ? `<p class="by-">${esc(d.sign)}</p>` : ''}</article>`,
  card: (d) => `<article class="visiting"><h2>${esc(d.title)}</h2>${paras(d)}${d.sign ? `<p class="by-">${esc(d.sign)}</p>` : ''}</article>`,
  note: (d) => {
    const who = [d.sign, d.title].map((x) => String(x ?? '').toLowerCase().split(/[ .,]/)[0]).find(writes) ?? 'you';
    return `<article class="sticky by-${who} large"><div class="hand">${d.title && d.title.toLowerCase() !== who ? `<p class="top">${hand(d.title, who)}</p>` : ''}${(d.body ?? []).map((t) => `<p>${hand(t.replaceAll('*', ''), who)}</p>`).join('')}${d.sign ? `<p class="by-">${hand(d.sign, who)}</p>` : ''}</div></article>`;
  },
  poster: (d) => `<article class="poster">${clipping()}<h2>${word(d.title, { crack: 23, slip: 7 })}</h2><div>${paras(d)}</div>${d.sign ? `<p class="by-">${icon('lamp')}${esc(d.sign)}</p>` : ''}</article>`,
  register: (d) => {
    const body = d.body ?? [];
    const wet = d.rows ? body.length - 1 : body.length;
    return `<article class="ledger"><h2>${esc(d.title)}</h2><ol>${body.map((t, i) => `<li class="${i === wet ? 'wet' : ''}"><b>${roman(i + 1)}</b><span>${i === wet ? hand(t.replace(/\.$/, '')) : lean(t)}</span></li>`).join('')}</ol>
      ${d.rows?.length ? `<ul>${d.rows.map(([t, how], i) => `<li class="${how === 'broken' ? 'broken' : 'kept'}">${seal(i + 1, how === 'broken' ? 'broken' : 'known')}<span>${esc(t)}</span><em>${esc(how)}</em></li>`).join('')}</ul>` : ''}${d.sign ? `<p class="by-">${esc(d.sign)}</p>` : ''}</article>`;
  },
};

export default function read(ui) {
  const { app } = ui;
  let d = ui.ask('read');
  if (!d) return null;
  const el = make('paper-', '<div class="holds scroll"></div><footer></footer>');
  const [box, foot] = el.children;
  const draw = () => {
    const skin = SKINS[d.skin] || d.skin === 'oath' ? d.skin : 'letter';
    el.dataset.skin = skin;
    if (skin === 'oath') {
      const all = clauses(d.body ?? []);
      const rest = (d.body ?? []).filter((t) => !/^\d+\./.test(t));
      box.replaceChildren(deed({ kind: 'oath', title: d.title, clauses: all.length ? all : [], foot: rest.map((t) => lean(t)).join('<br>') }));
    } else box.innerHTML = SKINS[skin](d);
    // Old paper has old edges.
    const old = box.querySelector('.ledger');
    if (old) old.style.clipPath = ragged(17, 0.26);
    const tick = box.querySelector('.box-');
    if (tick && d.tick) tick.innerHTML = `<button class="tick-" data-tick role="checkbox" aria-checked="${!!d.tick.on}" aria-label="${attr(d.tick.t)}"><i>${icon('tick')}</i><span>${lean(d.tick.t)}</span></button>`;
    foot.innerHTML = `<button class="on-" data-on>${d.more ? 'Turn over' : ['terms', 'board', 'poster'].includes(d.skin) ? 'Go on' : 'Put it down'}</button>${feet(['Enter', 'A', ''])}${shut}`;
    box.scrollTop = 0;
    if (skin === 'terms') requestAnimationFrame(run);
  };
  /** The terms run past, and at one place they stop. */
  const run = () => {
    const all = box.querySelector('.terms');
    const here = box.querySelector('.here');
    if (!all?.isConnected) return;
    all.style.setProperty('--to', `${Math.round(box.clientHeight * 0.47 - here.offsetTop - here.offsetHeight / 2)}px`);
    all.classList.add('runs');
    // Until now it could not be seen, and what cannot be seen cannot have the cursor.
    if (!el.contains(document.activeElement)) ui.first(el);
  };
  draw();
  app.sound.play(d.skin === 'board' || d.skin === 'poster' ? 'point' : 'paper', 0.7);
  const go = () => {
    if (!d.more) return void ui.done();
    const now = ui.ask('read next');
    d = now && typeof now === 'object' ? now : (ui.ask('read') ?? d);
    app.sound.play('leaf', 0.6);
    draw();
    ui.first(el);
  };
  const tick = () => {
    const on = !d.tick.on;
    ui.ask(`read tick ${+on}`);
    d.tick.on = on;
    app.sound.play(on ? 'pen_stroke' : 'next', 0.8);
    el.querySelector('.tick-').setAttribute('aria-checked', on);
  };
  el.addEventListener('click', (e) => {
    const b = e.target.closest('button');
    if (b && 'tick' in b.dataset) return tick();
    if (b && 'on' in b.dataset) return go();
    return undefined;
  });
  return {
    el,
    renew() {
      d = ui.ask('read') ?? d;
      draw();
      ui.first(el);
    },
    key(e) {
      const by = { ArrowDown: 1, ArrowUp: -1, PageDown: 5, PageUp: -5 }[e.code];
      if (by && box.scrollHeight > box.clientHeight + 4 && !el.querySelector('.tick-')) {
        box.scrollBy({ top: by * 70, behavior: 'smooth' });
        return true;
      }
      // Whatever one has in one's hand is put down with the key it was picked up with.
      if (e.code === 'KeyE' && !e.repeat && !document.activeElement?.closest?.('.tick-')) {
        go();
        return true;
      }
      return false;
    },
  };
}

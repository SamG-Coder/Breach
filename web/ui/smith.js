// Whoever sells something. Everybody has a counter of their own, and what a thing costs lies on it as a thing:
//
//   joss     an anvil, two very large hands and a very small hammer; what she needs is laid out in front of her
//   quince   a board with hooks. Whatever is not hers to give has left its outline
//   pym      a sheet of paper on which everything has been counted, and one's own number
//   flat     a mail order catalogue, by day, paid with the day's money
//
// Somebody new gets a table on two trestles. What there is and what it costs is up to the core: `smith` in PROTOCOL.md.
import { luck } from '../crack.js';
import { fit, frame } from '../balloon.js';
import { drawn, face } from '../faces.js';
import { hand } from '../hand.js';
import { icon, known } from '../icons.js';
import { touched } from '../keys.js';
import { word } from '../letters.js';
import { signature, stamp } from '../paper.js';
import { again, attr, calm, esc, feet, lean, make, replay, run, shut } from '../parts.js';
import { anvil, bigkey, crowns, goods, hammerhand, holdhand, hook, plank, thing } from './things.js';
import { weapon } from './weapons.js';

/** What one does with something, in the words of whoever sells it. */
const VERBS = { joss: 'Let her', quince: 'Take the key', pym: 'Sign for it', flat: 'Order it' };
/** Money has a unit, everything else a name. */
const MONEY = { coin: 'crowns', pay: 'in pay' };
/** What stands for it where there is only room for a sign. */
const SIGNS = { wax: 'seal', wicksteel: 'wickfire', paper: 'page', key: 'key' };
const sign = (k) => icon(SIGNS[k] ?? (known(k) ? k : 'thing'));
const short = (r) => r.cost.filter(([, , price, have]) => have < price);

export default function smith(ui) {
  const { app } = ui;
  let d = ui.ask('smith');
  if (!d) return null;
  const at = ['joss', 'quince', 'pym', 'flat'].includes(d.k) ? d.k : 'other';
  const still = () => calm.matches || !!app.settings.still;
  /** What is being looked at. */
  let on = Math.max(0, d.rows.findIndex((r) => r.ok && !r.done));
  let busy = false;
  const el = make(`counter at-${at}`, '');

  // ---------------------------------------------------------- What everybody has

  const says = () => `<div class="speaks">${drawn(d.k) ? face(d.k, d.w) : ''}<div class="voice v-people">${frame('people')}<span class="who tag">${esc(d.w)}</span><p>${lean(d.x)}</p></div></div>`;
  const purse = () => `<p class="have"><b data-coin>${d.coin}</b> ${at === 'flat' ? 'in the pocket' : 'crowns'}</p>`;
  const price = (r) =>
    r.done || !r.cost.length
      ? ''
      : `<span class="price">${r.cost.map(([k, n, p, have]) => `<i class="${have < p ? 'lacks' : ''}">${sign(k)}<b>${p}</b><em class="sr">${esc(n)}</em></i>`).join('')}</span>`;
  /** Why not, or what it takes. */
  const terms = (r) => {
    if (r.done) return at === 'flat' ? 'Delivered.' : 'Done.';
    const no = short(r);
    if (no.length) return `${no.map(([k, n, p, have]) => `${p - have} ${MONEY[k] ? (k === 'coin' ? (p - have === 1 ? 'crown' : 'crowns') : 'of your pay') : esc(n.toLowerCase())}`).join(' and ')} short.`;
    if (!r.cost.length) return 'It costs nothing.';
    return '';
  };
  const verb = (r) => `<button class="deal" data-buy="${attr(r.id)}" ${r.ok && !r.done ? '' : 'disabled'}>${r.done ? (at === 'flat' ? 'It is here' : 'Done') : r.ok ? VERBS[at] ?? 'Take it' : 'Not today'}</button>`;
  const list = () =>
    `<ul class="wares">${d.rows.map((r, i) => `<li><button class="ware ${i === on ? 'sel' : ''} ${r.done ? 'done' : ''} ${r.ok || r.done ? '' : 'dear'}" data-ware="${i}" data-pick><b>${esc(r.t)}</b><small>${lean(r.x)}</small>${r.own > 1 ? `<span class="own">You have ${r.own}</span>` : ''}${r.done ? icon('tick', 'got') : price(r)}</button></li>`).join('')}</ul>`;

  // ---------------------------------------------------------- Joss, and whoever has a table

  /** What it takes, laid out one beside the other. What one does not have is only an outline. */
  const laid = (r) => {
    if (r.done || !r.cost.length) return '';
    return r.cost
      .map(([k, n, p, have], i) => {
        const lacks = have < p;
        const pile = k === 'coin' || k === 'pay' ? crowns(Math.min(p, 640)) : `<span class="some n${Math.min(p, 5)}">${thing(k, n).repeat(Math.min(p, 5))}</span>`;
        return `<div class="cost ${lacks ? 'lacks' : ''}" style="--i:${i}">${pile}<span class="label"><b>${p}</b> ${esc(MONEY[k] ?? n)}${lacks ? `<em>${have ? `you have ${have}` : 'you have none'}</em>` : ''}</span></div>`;
      })
      .join('');
  };
  const forge = () => {
    const r = d.rows[on];
    // Whatever one carries lies on it. The book knows what that is.
    const w = d.weapon ?? ui.ask('book')?.weapon;
    const pic = at === 'joss' && w ? weapon(w.k, w.t ?? '') : null;
    return `<header><h1>${esc(d.t)}</h1>${purse()}</header>${says()}${list()}
      <div class="bench" style="--tap:${pic ? pic.at[0].toFixed(3) : 0.5}">${at === 'joss' ? anvil('worktop') : plank('worktop')}
        ${pic ? `<div class="lies" style="--r:${pic.ratio.toFixed(3)};--nx:${(pic.at[0] * 100).toFixed(1)}%;--ny:${(pic.at[1] * 100).toFixed(1)}%">${pic.svg}<i class="sparks" aria-hidden="true"></i></div>` : ''}
        ${at === 'joss' || !r ? '' : `<div class="this-one">${thing(r.p, r.t)}</div>`}<div class="things">${r ? laid(r) : ''}</div>
        ${at === 'joss' ? `${holdhand('left-hand')}${hammerhand('right-hand')}` : ''}</div>
      ${r ? `<div class="closes"><p>${terms(r)}</p>${verb(r)}${feet(['Enter', 'A', at === 'joss' ? 'Let her' : 'Take it'], ['Esc', 'B', 'Go'])}</div>` : ''}`;
  };

  // ---------------------------------------------------------- Mother Quince's board

  const inn = () => {
    const r = d.rows[on];
    const free = Math.max(0, (d.rows.length > 4 ? 8 : 4) - d.rows.length);
    return `<header><h1>${esc(d.t)}</h1>${purse()}</header>${says()}
      <div class="hooks n${Math.max(4, Math.ceil((d.rows.length + free) / 2))}">${d.rows
        .map((x, i) => `<button class="hangs-here ware ${i === on ? 'sel' : ''} ${x.done ? 'out' : ''} ${x.ok || x.done ? '' : 'dear'}" data-ware="${i}" data-pick><span class="nr">${i + 1}</span>${hook()}<span class="shape">${bigkey(x.p, true)}</span>${x.done ? '' : `<span class="key-on">${bigkey(x.p)}</span>`}<span class="slip-of"><b>${esc(x.t)}</b>${x.done ? '<em>out</em>' : price(x) || '<em>free</em>'}</span></button>`)
        .join('')}${`<span class="hangs-here empty" aria-hidden="true">${hook()}</span>`.repeat(free)}</div>
      ${r ? `<div class="closes"><h2>${esc(r.t)}</h2><p>${lean(r.x)}</p><p class="why-not">${r.done ? 'You still have this one. She counts them.' : terms(r)}</p>${verb(r)}${feet(['Enter', 'A', 'Take the key'], ['Esc', 'B', 'Go'])}</div>` : ''}`;
  };

  // ---------------------------------------------------------- Corporal Pym's sheet

  /** So many strokes that nobody would count them again. Except one. */
  const strokes = (n) => {
    const die = luck(n);
    let out = '';
    for (let i = 0; i < n; i++) {
      const [x, y] = [(i % 15) * 26 + 6 + Math.floor((i % 15) / 5) * 4, Math.floor(i / 15) * 17 + 4];
      for (let k = 0; k < 4; k++) out += `M${(x + k * 4 + die()).toFixed(1)} ${(y + die() * 1.4).toFixed(1)}l${(die() * 1.2 - 0.6).toFixed(1)} 10`;
      out += `M${(x - 2).toFixed(1)} ${(y + 9).toFixed(1)}l17-7`;
    }
    return `<svg class="strokes" viewBox="0 0 410 ${Math.ceil(n / 15) * 17 + 2}" aria-hidden="true"><path d="${out}"/></svg>`;
  };
  const sheet = () => {
    const r = d.rows[on];
    const [struck, fell, more] = d.tally ?? [['Struck', '4,000,106'], ['Fell', 'nought']];
    return `<header><h1>${esc(d.t)}</h1>${purse()}</header>${says()}
      <div class="clipboard"><i class="jaw"></i><div class="ruled-sheet">
        <section class="struck"><h3>${esc(struck[0])}</h3>${strokes(120)}<b>${esc(struck[1])}</b></section><section class="fell"><h3>${esc(fell[0])}</h3><div class="nothing"></div><b>${esc(fell[1])}</b></section>
        ${more ? `<p class="also">${hand(`${more[0]}: ${more[1]}.`, 'bea')}</p>` : ''}
        <ul class="wares">${d.rows.map((x, i) => `<li><button class="ware line ${i === on ? 'sel' : ''} ${x.done ? 'done' : ''} ${x.ok || x.done ? '' : 'dear'}" data-ware="${i}" data-pick><i class="box">${x.done ? '<svg viewBox="0 0 24 24"><path pathLength="1" d="M3 13l6 7L22 2"/></svg>' : ''}</i><b>${esc(x.t)}</b><small>${lean(x.x)}</small>${price(x)}</button></li>`).join('')}</ul>
        <p class="checked"><span>Counted by ${signature('Pym')}</span><span>Checked by ${signature('Pym')}</span></p></div></div>
      ${d.number ? `<div class="ticket"><small>Your number</small>${word(String(d.number))}<p>${d.serving ? `They are at ${d.serving}.` : 'Please wait to be called.'}</p></div>` : ''}
      ${r ? `<div class="closes"><p>${terms(r)}</p>${verb(r)}${feet(['Enter', 'A', 'Sign'], ['Esc', 'B', 'Go'])}</div>` : ''}`;
  };

  // ---------------------------------------------------------- The catalogue

  const PAGES = ['12', '31', '47', '58', '63'];
  const catalogue = () => {
    const r = d.rows[on];
    const card = (x, i) => {
      const [k, , p] = x.cost[0] ?? ['pay', '', 0];
      return `<button class="article ware a${i} ${i === on ? 'sel' : ''} ${x.done ? 'done' : ''} ${x.ok || x.done ? '' : 'dear'}" data-ware="${i}" data-pick><span class="art-pic">${x.id === 'lamp' ? `<svg class="burst" viewBox="-60 -60 120 120" aria-hidden="true"><polygon points="${Array.from({ length: 32 }, (_, k) => [Math.cos((k / 16) * Math.PI) * (k % 2 ? 44 : 57), Math.sin((k / 16) * Math.PI) * (k % 2 ? 44 : 57)].map((v) => v.toFixed(1)).join()).join(' ')}"/><text y="-9">Now</text><text y="10">with</text><text y="29">switch</text></svg>` : ''}${goods(x.id in { chair: 1, curtains: 1, kettle: 1, tree: 1, lamp: 1 } ? x.id : x.p, x.t)}</span><span class="blurb"><b>${esc(x.t)}</b><small>${lean(x.x)}</small></span><span class="tag-price">${x.done ? '' : `<b>${p}</b>`}<small>No. ${PAGES[i] ?? 70 + i}-${String(1040 + i * 37)}</small></span>${x.done ? `<span class="lands-on">${stamp('Delivered', 'green')}</span>` : ''}<svg class="loop" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true"><path pathLength="1" d="M58 2.500C30-1 4 5 2 18S24 39 55 38 99 30 98 17 74 1 36 4.500"/></svg></button>`;
    };
    return `<div class="magazine"><header><p>The mail order catalogue for people who mean to</p><h1>${word('Staying in')}</h1><p class="season">Autumn and winter</p></header>
        <div class="articles">${d.rows.map(card).join('')}</div>
        <aside class="order"><h2>Order form</h2>${r ? `<dl><dt>Article</dt><dd>${hand(r.t)}</dd><dt>Tonight</dt><dd class="plain-">${lean(r.tonight ?? r.x)}</dd><dt>You have</dt><dd>${hand(String(d.coin))}</dd>${r.done || !r.cost.length ? '' : `<dt>It costs</dt><dd>${hand(String(r.cost[0][2]))}</dd>`}</dl><p class="why-not">${terms(r)}</p>${verb(r)}` : ''}<p class="small-print">Delivery the same evening. We do not know how either.</p></aside><i class="staples"></i><i class="folio">12</i><i class="folio">13</i></div>
      <div class="closes">${feet(['Enter', 'A', 'Order'], ['Esc', 'B', 'Put it back'])}</div>`;
  };

  /** How much room each counter would like: what stands on its left, its width and its height, in rem. */
  const ROOM = { joss: [33, 63, 54], other: [33, 63, 54], quince: [35.5, 60, 48], pym: [36, 60, 53], flat: [0, 93, 50.5] };
  const fits = () => {
    const u = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const low = document.body.classList.contains('low');
    const [left, w, h] = ROOM[at];
    el.style.setProperty('--k', Math.min(1, (innerWidth / u - (low && left ? 25 : left)) / w, innerHeight / u / h).toFixed(3));
  };
  const DRAW = { joss: forge, quince: inn, pym: sheet, flat: catalogue, other: forge };
  const balloon = () => {
    const v = el.querySelector('.speaks .voice');
    if (v) fit(v, { to: at === 'flat' ? null : [v.getBoundingClientRect().left - 60, v.getBoundingClientRect().top + v.offsetHeight * 0.55] });
  };
  const draw = () => {
    el.innerHTML = DRAW[at]() + shut;
    requestAnimationFrame(balloon);
  };

  // ---------------------------------------------------------- Looking, and paying

  const look = (i) => {
    if (i === on || busy) return;
    on = i;
    again(el, draw);
    replay(el, 'looks');
  };
  const wait = (ms) => new Promise((go) => setTimeout(go, still() ? Math.min(ms, 60) : ms));
  /** What happens between a yes and the thing itself. */
  const PLAY = {
    async joss() {
      el.classList.add('takes');
      app.sound.play('coin', 0.7);
      await wait(420);
      // Anybody can hit hard.
      for (let i = 0; i < 3; i++) {
        replay(el, 'taps');
        await wait(110);
        app.sound.play(app.sound.sounds.has('tiny_hammer') ? 'tiny_hammer' : 'anvil', 0.4, 0, 1.9 + i * 0.12);
        await wait(200);
      }
      await wait(160);
    },
    async quince() {
      el.querySelector('.ware.sel')?.classList.add('taken');
      app.sound.play(app.sound.sounds.has('key_hook') ? 'key_hook' : 'lock', 0.8);
      await wait(520);
    },
    async pym() {
      el.querySelector('.ware.sel')?.classList.add('signed-for');
      app.sound.play('pen_stroke', 0.8);
      await wait(420);
    },
    async flat() {
      app.sound.play('stamp', 0.8);
      await wait(120);
    },
    async other() {
      app.sound.play('coin', 0.7);
      await wait(200);
    },
  };
  const buy = async (id) => {
    const r = d.rows.find((x) => x.id === id);
    if (busy || !r) return;
    const no = () => {
      app.sound.play('deny', 0.7);
      replay(el, 'refused');
    };
    if (!r.ok || r.done) return no();
    if (ui.ask(`smith buy ${id}`) === false) return no();
    busy = true;
    el.classList.add('busy');
    const was = d;
    await PLAY[at]();
    el.classList.remove('takes', 'busy');
    busy = false;
    if (!el.isConnected) return;
    d = ui.ask('smith') ?? d;
    on = Math.min(on, Math.max(0, d.rows.length - 1));
    // The same line may be the next step of the same thing.
    const same = d.rows.findIndex((x) => x.id === id);
    if (same >= 0) on = same;
    again(el, draw);
    replay(el, 'just');
    const out = el.querySelector('[data-coin]');
    if (out) {
      out.now = was.coin;
      run(out, d.coin);
    }
    const deal = el.querySelector('.deal:not(:disabled)');
    if (!touched() && !el.contains(document.activeElement)) (el.querySelector('.ware.sel') ?? deal)?.focus({ preventScroll: true });
  };

  el.addEventListener('click', (e) => {
    const b = e.target.closest('button');
    if (!b || busy) return;
    if (b.dataset.buy) return void buy(b.dataset.buy);
    if (b.dataset.ware === undefined) return;
    const i = +b.dataset.ware;
    // The arrow keys only look. A mouse looks by going there, so its click means it; a finger looks first.
    const same = i === on;
    look(i);
    if (same && b.meant) buy(d.rows[i].id);
  });
  // Enter and the button of a gamepad are clicks as well; those that `ui.go` makes come without a wish.
  el.addEventListener('pointerdown', (e) => {
    const b = e.target.closest('.ware');
    if (b) b.meant = +b.dataset.ware === on;
  });
  el.addEventListener('focusin', (e) => {
    const b = e.target.closest('.ware');
    if (b && +b.dataset.ware !== on) look(+b.dataset.ware);
  });

  draw();
  app.sound.play({ joss: 'clank', quince: 'door', pym: 'paper', flat: 'paper' }[at] ?? 'next', 0.5);
  const size = () => {
    fits();
    balloon();
  };
  fits();
  addEventListener('resize', size);
  return {
    el,
    focus: () => el.querySelector('.ware.sel')?.focus({ preventScroll: true }),
    renew() {
      d = ui.ask('smith') ?? d;
      on = 0;
      draw();
    },
    key(e) {
      if (busy) return true;
      const b = document.activeElement;
      if (['Enter', 'NumpadEnter', 'Space'].includes(e.code) && b?.dataset.ware !== undefined && el.contains(b)) {
        e.preventDefault();
        buy(d.rows[+b.dataset.ware].id);
        return true;
      }
      const n = +(/^(Digit|Numpad)([1-9])$/.exec(e.code)?.[2] ?? 0);
      if (n && d.rows[n - 1]) {
        el.querySelector(`[data-ware="${n - 1}"]`)?.focus({ preventScroll: true });
        return true;
      }
      return false;
    },
    pad(i) {
      const b = document.activeElement;
      if (i !== 0 || b?.dataset.ware === undefined) return false;
      if (!busy) buy(d.rows[+b.dataset.ware].id);
      return true;
    },
    close: () => removeEventListener('resize', size),
  };
}

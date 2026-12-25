// The phone. It is a thing in one's hand, so it looks the same by day and by night: messages, the Boards, that clip
// again, and what Tallowgate has to announce. On Friday it has one button.
import { balloon } from '../balloon.js';
import { luck } from '../crack.js';
import { drawn, face } from '../faces.js';
import { hand } from '../hand.js';
import { icon } from '../icons.js';
import { touched } from '../keys.js';
import { PATIENCE } from '../options.js';
import { esc, lean, make, shut } from '../parts.js';

/** What everybody has seen forty-one times: the Avenue, two rows of lamps, and somebody very small. It is on the poster, too. */
export function clipping() {
  const die = luck(5);
  let lamps = '';
  for (let i = 0; i < 7; i++) {
    const k = 0.24 + i * i * 0.05;
    for (const s of [-1, 1]) {
      const x = 160 + s * (16 + i * i * 4.6);
      const y = 96 + i * i * 1.55;
      const h = 34 * k + 12;
      lamps += `<path fill="#090b1c" d="M${x + s * h * 0.35 - h * 0.2} ${y}q${-h * 0.05} ${-h * 0.9} ${h * 0.2} ${-h * 1.7}q${h * 0.25} ${h * 0.8} ${h * 0.2} ${h * 1.7}Z"/><circle cx="${x}" cy="${y - h}" r="${h * 0.42}" fill="#ffb648" opacity=".25"/><path fill="#0a0c1c" d="M${x - 0.6} ${y}V${y - h}h1.200V${y}Z"/><path fill="#ffe0a0" d="M${x - h * 0.08} ${y - h}l${-h * 0.03} ${-h * 0.16}h${h * 0.22}l${-h * 0.03} ${h * 0.16}Z"/>`;
    }
  }
  const stars = Array.from({ length: 40 }, () => `<rect x="${(die() * 320).toFixed(1)}" y="${(die() * 80).toFixed(1)}" width="1" height="1" fill="#fff" opacity="${(0.3 + die() * 0.6).toFixed(2)}"/>`).join('');
  return `<svg class="shot" viewBox="0 0 320 180" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><defs><linearGradient id="ph-sky" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#12123a"/><stop offset=".5" stop-color="#5a4a8c"/><stop offset=".53" stop-color="#1b2048"/><stop offset="1" stop-color="#0d0f28"/></linearGradient></defs>
    <rect width="320" height="180" fill="url(#ph-sky)"/>${stars}<path fill="#bdf1ff" d="M186 0l10 22-5 14 12 30-3-28 6-18-10-20Z"/><path fill="#34355e" d="M146 95h28l150 85H-4Z"/>${lamps}
    <path fill="#141838" d="M166 40h28l4 6h-36ZM170 40l1-18h18l1 18Z"/><path fill="#c9b196" d="M173 47h14v12h-14Z"/><path fill="#1c2246" d="M168 58h24l10 44-4 2-6-18 2 52h-9l-5-34-5 34h-9l2-52-7 22-4-2Z"/><path fill="#090b1c" d="M205 6h2.200v132H205Z"/><circle cx="206" cy="8" r="9" fill="#ffb648" opacity=".45"/><path fill="#ffe9b8" d="M203 3h6v8h-6Z"/>
    <path fill="#ffd34d" d="M130 134h8l2 14h-3v16h-6v-16h-3ZM134 122a5 5 0 1 1 0 10 5 5 0 0 1 0-10Z"/></svg>`;
}
const APPS = { chat: 'Messages', boards: 'The Boards', clip: 'The Boards', news: 'BREACH', post: 'The Boards' };

export default function phone(ui) {
  const { app } = ui;
  let d = ui.ask('phone');
  if (!d) return null;
  const el = make('phone', `<div class="handset"><div class="lit"><div class="status"><b></b><i></i><span aria-hidden="true"></span></div><header></header><div class="feed scroll"><div class="rows"></div></div><footer></footer></div></div>`);
  const $ = (s) => el.querySelector(s);
  const [head, feed, rows, foot] = [$('header'), $('.feed'), $('.rows'), $('footer')];
  /** How many lines are there already, and how long the last one has been. */
  let have = 0;
  let still = 0;
  let which = '';

  /** Every balloon points at whoever says it. */
  const fit = (p) => {
    const path = p.querySelector('.frame path');
    const box = p.querySelector('.said-');
    const [w, h] = [box.offsetWidth, box.offsetHeight];
    if (w) path.setAttribute('d', balloon(w, h, { to: p.classList.contains('me') ? [w + 60, h * 0.7] : [-60, h * 0.7] }));
  };
  const chat = (r, was) => {
    const p = make(`msg ${r.me ? 'me' : ''}`, `${r.me ? '' : r.k === was ? '<span class="face none blank"></span>' : face(r.k, r.w)}<div class="said-"><svg class="frame" aria-hidden="true"><path/></svg><p>${!r.me && r.k !== was && r.w ? `<b>${esc(r.w)}</b>` : ''}${lean(r.t)}</p></div>`);
    return p;
  };
  const post = (r) => make(`entry- ${r.me ? 'mine' : ''}`, `${drawn(r.k) ? face(r.k, r.w) : ''}<div><b>${esc(r.me ? 'You' : r.w)}</b><p>${lean(r.t)}</p></div>${r.n ? `<span class="likes">${icon('heart')}${Number(r.n).toLocaleString('en-GB')}</span>` : ''}`);
  const note = (r) => make('para', `${r.w ? `<h4>${esc(r.w)}</h4>` : ''}<p>${lean(r.t)}</p>`);

  const draw = (fresh) => {
    if (which !== d.app + d.title) {
      which = d.app + d.title;
      have = 0;
      rows.replaceChildren();
      el.dataset.app = d.app;
      const one = d.app === 'chat' && (d.rows ?? []).find((r) => !r.me);
      head.innerHTML = `${one && drawn(one.k) ? face(one.k, one.w) : d.app === 'news' ? icon('lamp') : ''}<div><small>${APPS[d.app] ?? ''}</small><h2>${esc(d.title)}</h2></div>${shut}`;
      if (d.app === 'clip') rows.insertAdjacentHTML('beforebegin', `<div class="film">${clipping()}<i></i><b>${esc(d.of ?? '1:10')}</b></div>`);
      else el.querySelector('.film')?.remove();
    }
    $('.status b').textContent = d.at ?? '';
    if (d.app === 'post') offer();
    else {
      const all = d.rows ?? [];
      for (; have < all.length; have++) {
        const r = all[have];
        const p = d.app === 'chat' ? chat(r, all[have - 1]?.me ? null : all[have - 1]?.k) : d.app === 'news' ? note(r) : post(r);
        if (fresh) p.classList.add('fresh');
        rows.append(p);
        if (d.app === 'chat') fit(p);
      }
    }
    still = 0;
    el.querySelector('.writes')?.remove();
    if (d.more && d.app === 'chat') rows.append(make('msg writes', `<span class="face none blank"></span><i></i><i></i><i></i>`));
    bottom();
    feed.scrollTop = feed.scrollHeight;
  };
  /** What one can do now. */
  const bottom = () => {
    if (d.app === 'post') return;
    if (d.answers?.length) {
      foot.innerHTML = `<div class="answers">${d.answers.map((a, i) => `<button data-say="${i}">${hand(a)}</button>`).join('')}</div>`;
      if (!touched()) foot.querySelector('button').focus();
    } else {
      foot.innerHTML = d.more ? '' : `<button class="away-" data-done>Put it away</button>`;
      if (!d.more && !touched()) foot.querySelector('button').focus();
    }
  };
  /** Somebody wants to buy what he said. */
  const offer = () => {
    const bids = d.offers ?? [];
    rows.innerHTML = `<p class="draft">${hand(d.title)}</p>${bids.length ? `<ul class="bids">${bids.map(([who, what]) => `<li><span>${esc(who)}</span><b>${esc(what)}</b></li>`).join('')}</ul>` : ''}`;
    foot.innerHTML = `<div class="give"><button class="free" data-post="free">Post it.<br>To everyone.<br>Free.</button>${bids.length ? '<button class="keep-" data-post="keep">Keep it to myself</button>' : ''}</div>`;
    if (!touched()) foot.querySelector('button').focus();
  };

  const next = () => {
    const now = ui.ask('phone next');
    if (now && typeof now === 'object') d = now;
    else d = ui.ask('phone') ?? { ...d, more: false };
    app.sound.play('message', 0.5);
    draw(true);
  };
  const answer = (i) => {
    app.sound.play('pick', 0.6);
    const now = ui.ask(`phone answer ${i}`);
    d = now && typeof now === 'object' ? now : (ui.ask('phone') ?? { ...d, answers: [] });
    draw(true);
  };
  const go = () => (d.more ? next() : !d.answers?.length && d.app !== 'post' && ui.done());
  el.addEventListener('click', (e) => {
    const b = e.target.closest('button');
    if (b?.dataset.say) return answer(+b.dataset.say);
    if (b?.dataset.post) {
      app.sound.play(b.dataset.post === 'free' ? 'stamp' : 'next', 0.9);
      const r = ui.ask(`phone post ${b.dataset.post}`);
      if (r && typeof r === 'object') {
        d = r;
        draw(true);
      }
      return;
    }
    if (b && 'done' in b.dataset) return void ui.done();
    if (!b) go();
  });
  app.sound.play('phone_buzz', 0.5);
  return {
    el,
    also: ['phone'],
    focus() {},
    renew() {
      d = ui.ask('phone') ?? d;
      draw(true);
    },
    step(dt) {
      // Balloons are drawn round words that already stand somewhere, so this waits until they do.
      if (!which) draw(false);
      if (!d.more || d.answers?.length) return;
      // Messages come when they come, but nobody writes faster than one can read.
      still += dt;
      const last = d.rows?.at(-1)?.t ?? '';
      if (still > (0.9 + last.length * 0.042) * (PATIENCE[app.settings.patience] ?? 1)) next();
    },
    key(e) {
      if (['Enter', 'NumpadEnter', 'Space', 'KeyE'].includes(e.code) && !(document.activeElement instanceof HTMLButtonElement && el.contains(document.activeElement))) {
        e.preventDefault();
        if (!e.repeat) go();
        return true;
      }
      const n = +(/^(Digit|Numpad)([1-9])$/.exec(e.code)?.[2] ?? 0);
      if (n && d.answers?.[n - 1]) {
        answer(n - 1);
        return true;
      }
      return false;
    },
  };
}

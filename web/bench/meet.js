// A meeting made of cardboard: Gwen, her pointer and everybody at the table, painted flat, and somebody who judges nods as
// the core will. The lines, the windows and the running orders are those of docs/research/05-office-games.md, part 4.
//
//   ?show=meet                     the one of the story; also `meet mon` … `meet fri`, the full course
//   &from=31                       begins later
//   &play=dot|early|late|sleep|all somebody nods for you

const q = new URLSearchParams(location.search);
const PARRY = 0.19;
/** Backswing, and how early and how late still counts. */
const WINDOWS = { mon: [1.2, 0.45, 0.12], tue: [1.05, 0.4, 0.1], wed: [0.95, 0.35, 0.08], thu: [0.85, 0.31, 0.06], fri: [0.75, 0.27, 0.04] };
const LINES = {
  N1: 'Good morning. I\u2019ve brought **slides**.', N2: 'This line goes up. That\u2019s **good**.', N3: 'The quarter lasted three months, as **planned**.', N4: 'Our customers are, above all, **customers**.',
  N5: 'Communication is mostly **talking**.', N6: 'I\u2019ll read you this slide, word for **word**.', N7: 'Together we are more than one **person**.', N8: 'Every journey begins with a **spreadsheet**.',
  N9: 'This is the cost column. We call it **Colin**.', N10: 'The numbers speak for themselves, but rather **quietly**.', N11: 'If we all pull one rope, it gets **longer**.', N12: 'We take this offline, and then back **online**.',
  N13: 'Let me circle back to the **circle**.', N14: 'Less **paper**, more **printouts**.', N15: 'Think **big**, but inside the **box**.', N16: 'First we **align**, then we **realign**.', N17: 'Colin **grows**, and we grow with **him**.',
  N18: 'We **listen**, and then we **present**.', N19: 'I\u2019ll keep this short ... **ish**.', N20: 'The heart of this company is ... the **printer**.', N21: 'The winner of the quarter is ... the **quarter**.', N22: 'Isn\u2019t that a lovely **chart**?',
  N23: 'The projector is off, but the vision is **on**.', N24: 'That\u2019s everything. Have a good **weekend**.',
  X1: 'So you\u2019ll take the weekend **shift**?', X2: 'Shall I start again from the **beginning**?', X3: 'Could anyone do something about the **printer**?', X4: 'Shall I sing the next **slide**?', X5: 'You have all read the handbook, haven\u2019t **you**?',
  X6: 'Would seven in the morning suit **everyone**?', X7: 'The mascot costume still needs a **person**.', X8: 'Somebody will surely take the **minutes**.', X9: 'Another hour wouldn\u2019t hurt **anyone**.', X10: 'Whoever nods now organises the summer **party**.',
};
const SIGNS = { X1: 'The weekend shift', X2: 'All of it again, from the beginning', X3: 'Something about the printer', X4: 'A song', X5: 'The handbook. Favourite chapter: the index', X6: 'Seven in the morning', X7: 'The mascot costume. It is a badger', X8: 'The minutes', X9: 'Another hour', X10: 'The summer party' };
const ORDERS = {
  story: ['tue', 'The Budget', 60, '5 N1, 10 N2, 15 N9, 20 X1, 25 N14, 30 N17, 36 N20, 41 X3, 46 N19, 51 N24, 56 X2'],
  mon: ['mon', 'The Quarter', 47, '6 N1, 11 N2, 16 N3, 21 N4, 26 N5, 31 N6, 36 N7, 41 N8'],
  tue: ['tue', 'The Budget', 53, '5 N9, 10 N10, 14 N2, 19 X1, 24 N11, 29 N12, 34 X3, 38 N5, 43 N13, 48 X2'],
  wed: ['wed', 'The Workshop', 59, '5 N14, 10 N11, 15 X4, 20 N15, 25 N16, 30 X6, 35 N17, 40 N10, 45 X5, 49 N7, 54 N18'],
  thu: ['thu', 'The Vision', 56, '5 N19, 9 N8, 14 N20, 18 X3, 23 N17, 28 X7, 33 N22, 37 N13, 42 X8, 46 N5, 51 N21'],
  fri: ['fri', 'The Outlook', 58, '5 N23, 9 N22, 14 X9, 18 N16, 23 N21, 27 X1, 31 N2, 35 N17, 40 N20, 44 N10, 49 X10, 54 N24'],
};
const pick = (list) => list[Math.floor(Math.random() * list.length)];

class Meeting {
  constructor(name) {
    const [day, title, len, order] = ORDERS[name];
    Object.assign(this, { name, day, title, len });
    [this.arm, this.early, this.late] = WINDOWS[day];
    this.lines = order.split(', ').map((x, i) => {
      const [t, id] = x.split(' ');
      let text = '';
      const taps = [];
      for (const [k, part] of LINES[id].split('**').entries()) {
        if (k % 2) taps.push([text.length, text.length + part.length]);
        text += part;
      }
      const story = name === 'story';
      return {
        i, id, t: +t, text, taps, kind: taps.length > 1 ? 'double' : /\.\.\./.test(text) ? 'held' : 'single', offer: id[0] === 'X', sign: SIGNS[id],
        arm: this.arm, ring: day === 'mon' || (story && i < 3), glow: story || !['thu', 'fri'].includes(day),
      };
    });
    /** One entry for every tap: its second, its line, and what became of it. */
    this.taps = this.lines.flatMap((l) => l.taps.map((_, k) => ({ t: l.t + k * 0.6, l, k, how: null })));
    this.max = this.taps.reduce((s) => s + 2, 0);
    this.t = +(q.get('from') ?? 0);
    Object.assign(this, { points: 0, streak: 0, misses: 0, fidgets: 0, signed: [], nods: [], over: false, asleep: false, bob: -9, words: null, busy: -9, started: false });
    if (this.t) for (const x of this.taps) if (x.t < this.t) x.how = 'dot';
  }
  data() {
    const { day, title, len, early, late, over } = this;
    const rows = { by: 'gwen', day, title, len, early, late, parry: PARRY, rule: 'A nod counts as a signature. If it would promise something, don\u2019t.', lines: this.lines };
    if (!over) return rows;
    const share = this.points / this.max;
    const look = this.asleep ? 'Decisions reached: one. You agreed to it with your forehead.' : `Decisions reached: none. ${share >= 0.95 ? 'Posture: excellent.' : share >= 0.8 ? 'You looked interested.' : share >= 0.6 ? 'You were there.' : 'You were there in spirit.'}`;
    return { over, title, day, share, steady: [0.6, 0.8, 0.95].filter((x) => share >= x).length, minutes: look, signed: this.signed, asleep: this.asleep };
  }
  nod(t, b) {
    if (this.over || t - this.busy < 0.35) return;
    this.bob = t;
    const x = this.taps.find((y) => !y.how && t > y.t - this.arm - (y.l.kind === 'held' ? 0.5 : 0) && t < y.t + this.late);
    const d = x ? t - x.t : -9;
    this.busy = t;
    if (!x || d < -this.early || d > this.late) {
      this.fidgets++;
      if (x) x.how = 'fidget';
      b.emit({ e: 'nod', i: x?.l.i ?? -1, how: 'fidget', word: this.fidgets % 3 ? 'Too soon.' : 'A question at the back? No? Wonderful.', t: -1, g: 'early' });
      return b.emit({ e: 'sfx', n: 'nod_early', g: 0.7, p: 0, r: 1 });
    }
    const how = x.l.offer ? 'signed' : d < -PARRY ? 'polite' : d <= 0 ? 'dot' : 'late';
    this.give(x, how, d, b);
  }
  give(x, how, d, b) {
    x.how = how;
    const g = how === 'dot' ? (d > -0.05 ? 'letter' : d > -0.12 ? 'clean' : 'time') : how === 'late' ? 'late' : 'early';
    const word = {
      dot: pick(['On the dot.', 'Textbook.', 'Decisive.']), polite: pick(['Polite.', 'Eager.']), late: 'A touch late.', signed: 'Signed.', sat: x.l.id === 'X1' ? 'Not your Saturday.' : pick(['Well sat.', 'Nobody saw you.']), missed: pick(['You were with the plant.', 'You were elsewhere.']),
    }[how];
    this.points += { dot: 2, sat: 2, polite: 1, late: 1 }[how] ?? 0;
    const good = ['dot', 'polite', 'late', 'sat'].includes(how);
    this.streak = good ? this.streak + 1 : 0;
    this.misses = how === 'missed' ? this.misses + 1 : 0;
    if (how === 'signed') this.signed.push(x.l.sign);
    b.emit({ e: 'nod', i: x.l.i, k: x.k, how, word, ...(how === 'sat' || how === 'missed' ? {} : { t: +Math.max(-1, Math.min(1, d < 0 ? d / this.early : d / this.late)).toFixed(2), g }), ...(how === 'signed' ? { sign: x.l.sign } : {}) });
    b.emit({ e: 'sfx', n: { dot: 'nod_dot', polite: 'nod_polite', late: 'nod', signed: 'sticky', missed: 'cough' }[how] ?? 'none', g: 0.8, p: 0, r: 1 });
    if (this.streak && this.streak % 5 === 0) {
      b.emit({ e: 'meeting', k: 'biscuit' });
      b.emit({ e: 'sfx', n: 'biscuit', g: 0.8, p: 0, r: 1 });
    }
    if (this.misses > 3) {
      this.asleep = true;
      this.end = this.t + 2.2;
      b.emit({ e: 'meeting', k: 'asleep' });
      b.emit({ e: 'sfx', n: 'forehead', g: 1, p: 0, r: 1 });
    }
  }
  /** One picture: `dt` later. Paints the room and says what the HUD has to know. */
  frame(dt, w, h) {
    const b = window.bench;
    if (this.over || !b) return {};
    this.t += dt;
    const { t } = this;
    const auto = q.get('play');
    for (const x of this.taps) {
      if (x.how || t < x.t - 0.6) continue;
      const when = { dot: -0.06, early: -0.27, late: 0.06, all: -0.1 }[auto];
      if (when !== undefined && t >= x.t + when && (!x.l.offer || auto === 'all')) this.nod(x.t + when, b);
      if (!x.how && t > x.t + this.late) this.give(x, x.l.offer ? 'sat' : 'missed', 0, b);
    }
    if (t > (this.end ?? this.len)) {
      this.over = true;
      return { up: 'meet', upn: 1 };
    }
    const x = this.taps.find((y) => y.t > t - 0.28) ?? this.taps.at(-1);
    const left = x.t - t;
    const held = x.l.kind === 'held' ? 0.5 : 0;
    // Back, still for a moment, and then all at once.
    const back = this.arm + held;
    const second = x.k > 0;
    const drawn = left > back || left < 0 ? 0 : Math.min(1, second ? (0.6 - left) * 4 : (back - left) * 3.4) * (left < 0.09 ? left / 0.09 : 1);
    const p = paint(b.g, w, h, this, { left, drawn, after: left < 0 ? -left : 0 });
    return {
      up: 'meet', upn: 1,
      meet: {
        t: +t.toFixed(2), i: x.l.i, in: +left.toFixed(2), arm: +drawn.toFixed(2), ...((x.l.ring || this.misses > 1) && left > 0 && left < this.arm ? { ring: +(left / this.arm).toFixed(2) } : {}), ...(x.l.glow ? { mark: x.l.offer ? 'cross' : 'star' } : {}),
        glint: left > 0 && left < 0.27, streak: this.streak, steady: +(this.points / this.max).toFixed(2), at: p.at, tip: p.tip, mouth: p.mouth, head: p.head,
      },
    };
  }
}

// ------------------------------------------------------------ The room

function paint(g, W, H, m, { left, drawn, after }) {
  const c = g.canvas;
  const k = Math.max(c.width / 1600, c.height / 900);
  const [ox, oy] = [(c.width - 1600 * k) / 2, (c.height - 900 * k) * 0.35];
  g.save();
  g.setTransform(k, 0, 0, k, ox, oy);
  const f = (col, ...p) => {
    g.fillStyle = col;
    g.beginPath();
    p.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
    g.fill();
  };
  const o = (col, x, y, a, b2 = a, r = 0) => {
    g.fillStyle = col;
    g.beginPath();
    g.ellipse(x, y, a, b2, r, 0, 7);
    g.fill();
  };
  const box = (col, x, y, w, h) => f(col, [x, y], [x + w, y], [x + w, y + h], [x, y + h]);
  const dark = m.day === 'fri';
  box('#d8cdb9', 0, 0, 1600, 470);
  box('#4d8380', 0, 430, 1600, 170);
  box('#8a5b3a', 0, 424, 1600, 10);
  box('#59646c', 0, 590, 1600, 320);
  // Rain, and a harbour behind it.
  for (const x of [40, 1360]) {
    box('#cfe2e6', x, 60, 220, 330);
    f('#b4cdd3', [x, 330], [x, 260], [x + 60, 236], [x + 130, 268], [x + 220, 240], [x + 220, 390], [x, 390]);
    box('#24494c', x + 104, 60, 12, 330);
    for (const y of [54, 160, 390]) box('#24494c', x - 8, y, 236, 9);
    for (const s of [-8, 220]) box('#24494c', x + s, 54, 9, 345);
  }
  // The board, and Colin.
  box('#24343a', 508, 118, 584, 392);
  box(dark ? '#5c6470' : '#fbf8ef', 520, 130, 560, 368);
  if (!dark) {
    box('#24343a', 556, 162, 190, 12);
    box('#b9c2c0', 556, 184, 120, 7);
    const grown = Math.min(1.12, 0.3 + (m.t / m.len) * 0.86);
    [[590, 0.42, '#6fa39f'], [680, 0.34, '#6fa39f'], [770, grown, '#d9503a'], [860, 0.38, '#6fa39f'], [950, 0.3, '#6fa39f']].forEach(([x, v, col]) => box(col, x, 470 - v * 330, 62, v * 330));
    box('#24343a', 556, 468, 490, 6);
    g.fillStyle = '#24343a';
    g.font = '600 20px serif';
    g.fillText('Colin', 780, 492);
  }
  // Gwen. Her pointer is a little longer with every slide.
  const spot = [905, 300];
  const long = 170 + 150 * (m.t / m.len);
  const shoulder = [1190, 372];
  const reach = Math.atan2(spot[1] - shoulder[1], spot[0] - shoulder[0]);
  const arm = 105;
  const whole = Math.hypot(spot[0] - shoulder[0], spot[1] - shoulder[1]);
  const kick = after < 0.2 ? Math.sin(after * 40) * 0.02 * (1 - after * 5) : 0;
  const rest = left > 1.6 || after > 0.24 ? 0.13 : 0;
  const way = reach + drawn * 0.72 + rest * (1 - drawn) + kick;
  const hand = [shoulder[0] + Math.cos(way) * arm, shoulder[1] + Math.sin(way) * arm];
  const tip = [shoulder[0] + Math.cos(way) * whole, shoulder[1] + Math.sin(way) * whole];
  const grip = [hand[0] - Math.cos(way) * Math.max(0, long + arm - whole), hand[1] - Math.sin(way) * Math.max(0, long + arm - whole)];
  f('#3c3f52', [1180, 470], [1262, 470], [1276, 700], [1168, 700]);
  f('#7b6fb0', [1172, 372], [1200, 346], [1246, 346], [1274, 376], [1266, 480], [1176, 480]);
  o('#e9c0a0', 1222, 292, 32, 40);
  o('#c9834a', 1222, 268, 42, 34);
  f('#c9834a', [1181, 268], [1180, 330], [1196, 336], [1194, 270]);
  f('#c9834a', [1263, 268], [1266, 330], [1250, 336], [1250, 270]);
  g.strokeStyle = '#24343a';
  g.lineWidth = 3;
  g.strokeRect(1196, 284, 20, 15);
  g.strokeRect(1222, 284, 20, 15);
  const talks = left > m.arm && left < m.arm + 2.8 ? Math.abs(Math.sin(m.t * 17)) : left < 0.05 && left > -0.3 ? 1 : 0;
  o('#8c3b34', 1216, 316, 7, 2 + 5 * talks);
  g.lineCap = 'round';
  g.strokeStyle = '#3b2a22';
  g.lineWidth = 7;
  g.beginPath();
  g.moveTo(...grip);
  g.lineTo(...tip);
  g.stroke();
  g.strokeStyle = '#7b6fb0';
  g.lineWidth = 30;
  g.beginPath();
  g.moveTo(1190, 376);
  g.lineTo(...hand);
  g.stroke();
  o('#e9c0a0', ...hand, 15);
  // Everybody else: they nod a moment after the tap, except Dom, who nods exactly on it, without looking up.
  const nods = (late, deep) => {
    const a = m.t - Math.max(...m.taps.filter((x) => x.t + late <= m.t && !x.l.offer).map((x) => x.t + late), -9);
    return a < 0.4 ? Math.sin((a / 0.4) * Math.PI) * deep : 0;
  };
  const seat = (x, y, s, cloth, skin, hair, d, more) => {
    f(cloth, [x - 74 * s, y + 150 * s], [x - 62 * s, y + 40 * s], [x - 24 * s, y + 18 * s], [x + 24 * s, y + 18 * s], [x + 62 * s, y + 40 * s], [x + 74 * s, y + 150 * s]);
    o(skin, x, y - 16 * s + d, 27 * s, 33 * s);
    o(hair, x, y - 28 * s + d, 35 * s, 30 * s);
    more?.(y + d);
  };
  seat(330, 560, 0.86, '#e0566e', '#a8704a', '#e0566e', nods(0.12, 10));
  seat(470, 548, 0.8, '#e6b23c', '#c98d62', '#2a231f', nods(0.17, 9));
  seat(1330, 566, 0.9, '#8ed8c2', '#f0c49d', '#ff8aa6', nods(0.05, 12));
  // The table.
  f('#d9b184', [236, 640], [1364, 640], [1700, 960], [-100, 960]);
  f('#b98d61', [236, 640], [1364, 640], [1370, 650], [230, 650]);
  f('#fbf7ec', [560, 684], [664, 684], [650, 730], [536, 730]);
  f('#fbf7ec', [1010, 684], [1110, 684], [1140, 732], [1026, 732]);
  o('#c4a076', 790, 706, 32, 12);
  box('#f3ede0', 764, 668, 52, 36);
  o('#5a3420', 790, 669, 24, 8);
  // Tam puts one cube on another, one for every good nod in a row.
  for (let i = 0; i < Math.min(9, m.streak); i++) box(i % 2 ? '#ffffff' : '#efeee8', 1236 + (i % 3) * 1.5, 640 - i * 17, 18, 16);
  seat(120, 660, 1.5, '#5f9a92', '#8a5a3c', '#17161f', 0, (y) => {
    g.strokeStyle = '#e8983a';
    g.lineWidth = 11;
    g.beginPath();
    g.arc(120, y - 40, 56, Math.PI * 1.08, Math.PI * 1.92);
    g.stroke();
    box('#e8983a', 56, y - 48, 20, 44);
    box('#e8983a', 164, y - 48, 20, 44);
  });
  const beat = m.t % 1;
  const lift = beat < 0.12 ? beat / 0.12 : Math.min(1, (1 - beat) / 0.1);
  g.strokeStyle = '#ffb52e';
  g.lineWidth = 8;
  g.beginPath();
  g.moveTo(262, 742);
  g.lineTo(318, 770 - lift * 26);
  g.stroke();
  seat(1476, 664, 1.5, '#dfe5e8', '#e9b996', '#1b1c28', nods(0, 22));
  // Oneself, from behind.
  const own = m.t - m.bob < 0.35 ? Math.sin(((m.t - m.bob) / 0.35) * Math.PI) : 0;
  const [hx, hy] = [392, 806 + own * 40];
  f('#7a86a0', [hx - 190, 960], [hx - 150, 900], [hx - 58, 872], [hx + 58, 872], [hx + 150, 900], [hx + 190, 960]);
  o('#d9a27e', hx, hy + 40, 40, 44);
  o('#2b2c3c', hx, hy, 74, 72 - own * 6);
  o('#35374a', hx - 16, hy - 20, 46, 40);
  if (dark) box('rgb(8 10 26 / .62)', -200, -200, 2000, 1300);
  g.restore();
  const px = ([x, y]) => [+(((x * k + ox) / c.width) * W).toFixed(1), +(((y * k + oy) / c.height) * H).toFixed(1)];
  return { at: px(spot), tip: px(tip), mouth: px([1206, 330]), head: px([hx + 84, hy - 60]) };
}

const example = (name) => {
  let m = null;
  let last = 0;
  const get = () => (m ??= new Meeting(name));
  return {
    skin: 'day',
    pic: 'white',
    hud(t, w = 1600, h = 900) {
      const dt = Math.max(0, t - last);
      last = t;
      return { goal: { h: 'Tuesday', t: 'Nod. Never at an offer.', n: '' }, use: undefined, tags: undefined, time: '11:00', place: 'The meeting room', ...get().frame(dt, w, h) };
    },
    answers: {
      meet: () => get().data(),
      'meet nod': (l, b) => (get().nod(+(l.split(' ')[2] ?? get().t), b), true),
      'meet skip': () => ((get().over = true), true),
      'meet done': (l, b) => {
        if (!get().over) return false;
        b.what.hud = {};
        return true;
      },
    },
  };
};
export default { many: { meet: example('story'), 'meet mon': example('mon'), 'meet tue': example('tue'), 'meet wed': example('wed'), 'meet thu': example('thu'), 'meet fri': example('fri') } };

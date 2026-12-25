// Thursday at Oona's. Whatever is bound here is bound for good, until the page is loaded again.
const S = (k, n, lvl, x, art = false) => ({ k, n, lvl, use: lvl === 3 ? 1 : 0.4, art, x });
const start = () => ({
  said: 'Two into one. It can\u2019t be undone. I say that to everybody.',
  skills: [
    S('slipstream', 'Slipstream', 3, 'A late dodge makes you faster for a while.'),
    S('countersign', 'Countersign', 3, 'A late parry answers by itself.'),
    S('smallprint', 'Small Print', 1, 'Every oath shows one clause more.'),
    S('dashcut', 'Dash Cut', 3, 'Through them, and out on the other side.', true),
    S('crescent', 'Crescent', 3, 'A cut that goes on without you.', true),
    S('wickfire', 'Wickfire', 2, 'Your weapon carries a flame.', true),
    S('secondwind', 'Second Wind', 3, 'Out of breath once, you get half of it back at once.'),
    S('quickdraught', 'Quick Draught', 2, 'A draught is drunk in half the time.'),
    S('fullstop', 'Full Stop', 3, 'Everything within reach has heard you.', true),
  ],
  pairs: [
    { a: 'countersign', b: 'crescent', k: 'replyall', n: 'Reply All', x: 'A parry answers everybody around you.', ok: true, known: true },
    { a: 'countersign', b: 'dashcut', k: 'permylast', n: '', x: '', ok: true, known: false },
    { a: 'slipstream', b: 'dashcut', k: 'outofoffice', n: 'Out of Office', x: 'Gone for two seconds. They look for you.', ok: true, known: true },
    { a: 'slipstream', b: 'crescent', k: 'carboncopy', n: '', x: '', ok: true, known: false },
    { a: 'fullstop', b: 'countersign', k: 'harddeadline', n: 'Hard Deadline', x: 'The next breach goes off like a bomb.', ok: true, known: true },
    { a: 'secondwind', b: 'slipstream', k: 'longweekend', n: 'Long Weekend', x: 'Healing, over time.', ok: true, known: true },
    { a: 'wickfire', b: 'crescent', k: 'carboncopy', n: '', x: '', ok: false, known: false },
  ],
});
const NAMES = { permylast: ['Per My Last Email', 'The same cut again, harder.'], carboncopy: ['Carbon Copy', 'The wave repeats.'] };
let d = start();
export default {
  skin: 'night',
  up: true,
  hud: { goal: undefined, boss: undefined, oath: undefined, party: undefined, danger: false, near: 0, lock: undefined, mood: 'town' },
  before: () => (d = start()),
  answers: {
    bind: () => d,
    'bind make': (line) => {
      const k = line.split(' ')[2];
      const p = d.pairs.find((x) => x.k === k && x.ok);
      if (!p) return false;
      const [n, x] = p.known ? [p.n, p.x] : NAMES[k];
      const art = d.skills.find((s) => s.k === p.a).art || d.skills.find((s) => s.k === p.b).art;
      d = structuredClone(d);
      d.skills = [...d.skills.filter((s) => s.k !== p.a && s.k !== p.b), { k, n, lvl: 3, use: 1, art, x }];
      d.pairs = d.pairs.filter((y) => ![y.a, y.b].some((z) => z === p.a || z === p.b));
      return d;
    },
  },
};

// Four counters, and a small stand-in for the core: whatever is bought is paid for, and what one cannot pay stays there.
const joss = () => ({
  k: 'joss', w: 'Joss Ferrow', t: 'The Forge', x: 'Bring it here. Gently.', coin: 264, weapon: { k: 'longblade1', t: 'Ferrow longblade', plus: 3 },
  rows: [
    { id: 'edge', p: 'blade', t: 'Longblade +4', x: 'Attack 25 to 28', cost: [['coin', 'Coin', 120, 264], ['ash', 'Lamp ash', 2, 3]], own: 0, done: false, ok: true },
    { id: 'notch', p: 'minus', t: 'Grind out the notch', x: 'She has already shaken her head.', cost: [['coin', 'Coin', 5, 264]], own: 0, done: false, ok: true },
    { id: 'steel', p: 'wickfire', t: 'Wicksteel longblade', x: 'It would hum near lamps.', cost: [['coin', 'Coin', 300, 264], ['wicksteel', 'Wicksteel', 1, 0], ['wax', 'Sealing wax', 2, 1]], own: 0, done: false, ok: false },
    { id: 'trade', p: 'gavel', t: 'Another trade', x: 'Twins, gavel or pike. Habits come along.', cost: [['coin', 'Coin', 60, 264]], own: 0, done: false, ok: true },
  ],
});
const quince = () => ({
  k: 'quince', w: 'Mother Quince', t: 'The Inn', x: 'Nobody has ever left without breakfast. Or with a key.', coin: 264,
  rows: [
    { id: 'bed', p: 'bed', t: 'A night in a bed', x: 'You wake up whole, and there is porridge.', cost: [['coin', 'Coin', 8, 264]], own: 0, done: false, ok: true },
    { id: 'window', p: 'bed', t: 'The bed by the window', x: 'So that the others can sleep.', cost: [], own: 1, done: true, ok: false },
    { id: 'draught', p: 'draught', t: 'Draught', x: 'Red, warm, not wine.', cost: [['coin', 'Coin', 15, 264]], own: 3, done: false, ok: true },
    { id: 'soup', p: 'cup', t: 'Soup', x: 'Breath comes back faster until morning. It is mostly onions.', cost: [['coin', 'Coin', 4, 264]], own: 0, done: false, ok: true },
    { id: 'candle', p: 'lamp', t: 'A light for the road', x: 'Small blots think twice.', cost: [['coin', 'Coin', 300, 264]], own: 0, done: false, ok: false },
    { id: 'wax', p: 'wax', t: 'Sealing wax', x: 'She found it in a pocket. Not hers.', cost: [['coin', 'Coin', 22, 264]], own: 1, done: false, ok: true },
  ],
});
const pym = () => ({
  k: 'pym', w: 'Corporal Pym', t: 'The Queue', x: 'One blow each. Have your weapon ready.', coin: 264, number: '4,113', serving: 61, tally: [['Struck', '4,000,106'], ['Fell', 'nought'], ['Served', 'one']],
  rows: [
    { id: 'number', p: 'note', t: 'A number', x: 'For the queue. Friday, he thinks. Or spring.', cost: [], own: 1, done: true, ok: false },
    { id: 'chair', p: 'person', t: 'A folding chair', x: 'Nobody sits down. Everybody asks.', cost: [['coin', 'Coin', 9, 264]], own: 0, done: false, ok: true },
    { id: 'copy', p: 'page', t: 'The tally, copied out', x: 'Shows where he has been struck. Everywhere.', cost: [['coin', 'Coin', 30, 264]], own: 0, done: false, ok: true },
  ],
});
const flat = () => ({
  k: 'flat', w: 'Staying In', t: 'Staying In', x: 'The mail order catalogue for people who mean to.', coin: 41,
  rows: [
    { id: 'chair', p: 'chair', t: 'A proper chair', x: 'Holds you up. You will not notice until you do.', tonight: 'Breath comes back a little sooner.', cost: [['pay', 'Pay', 38, 41]], own: 0, done: false, ok: true },
    { id: 'curtains', p: 'curtains', t: 'Blackout curtains', x: 'Night, whenever you like.', tonight: 'Once a night a blot walks past you.', cost: [['pay', 'Pay', 26, 41]], own: 0, done: false, ok: true },
    { id: 'kettle', p: 'kettle', t: 'A real kettle', x: 'It says that it is boiling, and it is.', tonight: 'Draughts work half as well again.', cost: [['pay', 'Pay', 18, 41]], own: 1, done: true, ok: false },
    { id: 'tree', p: 'tree', t: 'A cat tree', x: 'Three floors, no lift. Cat not included.', tonight: 'You land on your feet.', cost: [['pay', 'Pay', 45, 41]], own: 0, done: false, ok: false },
    { id: 'lamp', p: 'lamp', t: 'A second lamp', x: 'So that one can always be left on.', tonight: 'The first lamp you light stays lit.', cost: [['pay', 'Pay', 22, 41]], own: 0, done: false, ok: true },
  ],
});
const stranger = () => ({ k: 'stranger', w: 'Somebody with a cart', t: 'A cart', x: 'All of it fell off something.', coin: 40, rows: quince().rows.slice(2) });

/** What each of them has to say once it is paid. */
const AFTER = { edge: 'There. Now it is your fault again.', notch: 'It stays. Keep your money. No, half of it.', trade: 'Mind your knuckles. Everybody forgets the knuckles.', bed: 'Breakfast is at six. It is always at six.', draught: 'Do not ask what is in it. I do not, either.', soup: 'Onions, mostly.', wax: 'It was in the washing.', chair: 'He sat down. On the first day. I made a note.', copy: 'Struck, four million one hundred and six times.' };
let d = joss();
const answers = {
  smith: () => d,
  book: () => ({ weapon: { k: 'longblade1', t: 'Ferrow longblade', plus: 3 } }),
  'smith buy': (line) => {
    const id = line.split(' ')[2];
    const r = d.rows.find((x) => x.id === id);
    if (!r?.ok || r.done) return false;
    d = structuredClone(d);
    const mine = d.rows.find((x) => x.id === id);
    for (const [k, , p] of mine.cost) {
      if (k === 'coin' || k === 'pay') d.coin -= p;
      for (const x of d.rows) for (const c of x.cost) if (c[0] === k) c[3] -= p;
    }
    if (id === 'edge') Object.assign(mine, { t: `Longblade +${+mine.t.at(-1) + 1}`, x: 'Attack 28 to 30' });
    else if (['draught', 'soup', 'wax'].includes(id)) mine.own++;
    else mine.done = true;
    for (const x of d.rows) x.ok = !x.done && x.cost.every((c) => c[3] >= c[2]);
    d.x = AFTER[id] ?? d.x;
    return true;
  },
};
const calm = { goal: undefined, boss: undefined, oath: undefined, party: undefined, danger: false, near: 0, lock: undefined, mood: 'town', up: 'smith' };
const one = (skin, make, change) => ({
  skin, up: true, window: 'smith', pic: skin === 'day' ? 'office' : 'avenue', hud: skin === 'day' ? { use: undefined, tags: undefined, goal: undefined } : calm, answers,
  before: () => {
    d = make();
    change?.(d);
  },
});
export default {
  many: {
    smith: one('night', joss),
    'smith quince': one('night', quince),
    'smith pym': one('night', pym),
    'smith flat': one('day', flat),
    'smith other': one('night', stranger),
    'smith dear': one('night', joss, (x) => {
      x.coin = 12;
      x.x = 'You can look. Looking is free. Do not breathe on it.';
      x.weapon = { k: 'gavel0', t: 'Fence post' };
      for (const r of x.rows) {
        r.cost.forEach((c) => c[0] === 'coin' && (c[3] = 12));
        r.ok = r.cost.every((c) => c[3] >= c[2]);
      }
    }),
  },
};

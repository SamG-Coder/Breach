// Everything about oneself, and a small stand-in for the core that lets one spend points and move arts about.
const own = () => ({
  name: 'OutOfOffice', badge: 'Sam', lvl: 22, xp: 212, need: 640, points: 3, coin: 264, pay: 41, hp: 226, hpm: 262, atk: 41, origin: 'Clerk', disc: 'longblade',
  trades: [['Longblade', 'The widest parry', 'Nothing special without it'], ['Clerk', 'Every oath shows its first clause', 'A tenth less attack']],
  stats: [
    { k: 'vigour', t: 'Vigour', x: 'Eight more health.', n: 14 },
    { k: 'breath', t: 'Breath', x: 'Longer before you are out of it.', n: 11 },
    { k: 'strength', t: 'Strength', x: 'Every blow lands harder.', n: 16 },
    { k: 'swiftness', t: 'Swiftness', x: 'Every blow comes sooner.', n: 9 },
    { k: 'craft', t: 'Craft', x: 'Arts do more.', n: 8 },
    { k: 'luck', t: 'Luck', x: 'A wider weak side, a fuller coin.', n: 5 },
  ],
  weapon: { k: 'longblade1', t: 'Ferrow longblade', x: 'Straight, for once.', plus: 3, atk: 25, own: ['Riposte.', 'A light blow within half a second of a parry does more than twice the damage.'] },
  skills: [
    { k: 'slipstream', n: 'Slipstream', lvl: 2, use: 0.4, art: false, slot: null, x: 'A late dodge makes you faster for a while.' },
    { k: 'countersign', n: 'Countersign', lvl: 3, use: 1, art: false, slot: null, x: 'A late parry answers by itself.' },
    { k: 'dashcut', n: 'Dash Cut', lvl: 2, use: 0.8, art: true, slot: 0, x: 'Through them, and out on the other side.', wait: 14 },
    { k: 'crescent', n: 'Crescent', lvl: 3, use: 1, art: true, slot: 1, x: 'A cut that goes on without you.', wait: 18 },
    { k: 'wickfire', n: 'Wickfire', lvl: 1, use: 0.3, art: true, slot: null, x: 'Your weapon carries a flame. Not everybody is allowed to hit that.', wait: 30 },
    { k: 'fullstop', n: 'Full Stop', lvl: 1, use: 0.1, art: true, slot: null, x: 'Everything within reach has heard you.', wait: 24 },
    { k: 'secondwind', n: 'Second Wind', lvl: 1, use: 0.7, art: false, slot: null, x: 'Out of breath once, you get half of it back at once.' },
  ],
  slots: 4,
  habits: [['Late dodges', 31], ['Parries', 24], ['Counters', 12], ['Patience', 8], ['Lamps', 7], ['Standing by', 4]],
  things: [{ k: 'draught', t: 'Draught', x: 'Red, warm, not wine.', n: 3 }, { k: 'ash', t: 'Lamp ash', x: 'From lamps that have done their time.', n: 2 }, { k: 'ink', t: 'Ink', x: 'Still a little annoyed.', n: 7 }, { k: 'paper', t: 'Folded paper', x: 'It remembers having been a wolf.', n: 4 }, { k: 'key', t: 'Key to the bed by the window', x: 'Borrowed. She counts them.', n: 1 }],
  oaths: [
    { n: 'The oath of the Long Avenue', by: 'The Last Lamplighter', clauses: [
      { n: 1, t: 'While a lamp burns on the Avenue, its keeper shall not fall.', s: 'known', case: '5' },
      { n: 2, t: 'The keeper shall let no lamp stand dark.', s: 'known', case: '10' },
      { n: 3, t: 'The keeper shall raise no hand against one who carries a light.', s: 'cracked', case: '8' },
      { n: 4, t: '', s: 'unknown' },
      { n: 5, t: 'This oath ends when', s: 'torn' },
    ] },
    { n: 'The terms of Tollbridge', by: 'The Toll Keeper', clauses: [{ n: 1, t: 'None shall pass who has not paid.', s: 'known' }, { n: 2, t: 'The Keeper shall strike no one before the bell.', s: 'broken', case: '1' }] },
    { n: 'Three folds', by: 'Dogear', clauses: [{ n: 1, t: 'Three folds, then I lie flat.', s: 'broken', case: '4' }] },
    { n: 'The hours of the Archive', by: 'The Registrar', clauses: [{ n: 1, t: 'In opening hours I lose nothing.', s: 'broken', case: '12' }, { n: 2, t: 'What is filed stays filed.', s: 'known' }] },
  ],
  titles: ['Fine Print', 'Asked Hal to wait'],
  notes: [{ t: 'Served', x: 'World\u2019s End. Friday, midnight.' }, { t: '4,113', x: 'My number. They are at 61.' }, { t: 'Third theory', x: 'Put out every lamp at once. Nobody has tried.' }],
  friends: [['nell', 'Nell', 2], ['tam', 'Tam', 1], ['dom', 'Dom', 1]], cases: [11, 1],
});
/** What a point does to the sums: roughly what the core would say. */
const WORTH = [['hpm', 8], null, ['atk', 1], null, null, null];
let b = own();
const answers = {
  book: () => b,
  'book stat': (line) => {
    const i = +line.split(' ')[2];
    if (!b.points) return false;
    b = structuredClone(b);
    b.points--;
    b.stats[i].n++;
    if (WORTH[i]) b[WORTH[i][0]] += WORTH[i][1];
    return true;
  },
  'book unstat': (line) => {
    const i = +line.split(' ')[2];
    if (b.points >= 3) return false;
    b = structuredClone(b);
    b.points++;
    b.stats[i].n--;
    if (WORTH[i]) b[WORTH[i][0]] -= WORTH[i][1];
    return true;
  },
  'book art': (line) => {
    const [, , k, n] = line.split(' ');
    b = structuredClone(b);
    const s = b.skills.find((x) => x.k === k);
    const to = n === undefined ? null : +n - 1;
    const there = b.skills.find((x) => x.art && x.slot === to && to !== null);
    if (there) there.slot = s.slot;
    s.slot = to;
    return true;
  },
  'book done': true,
};
const calm = { goal: undefined, boss: undefined, oath: undefined, party: undefined, danger: false, near: 0, lock: undefined };
const one = (skin, arg, change) => ({ skin, pic: skin === 'day' ? 'office' : 'avenue', hud: skin === 'day' ? { use: undefined } : calm, window: 'book', arg, answers, before: (app) => {
  b = own();
  change?.(b);
  // Which half of the week it is has to be known before the first picture.
  app.h = { m: 'walk', real: skin === 'day' };
  app.dress();
} });
/** Monday: nothing has happened yet, and a book has to be able to say so. */
const bare = (x) => Object.assign(x, { name: 'Sam', lvl: 1, xp: 12, need: 72, points: 0, coin: 12, skills: [], habits: [], oaths: [], titles: [], notes: [], friends: [], things: [], cases: [0, 0], weapon: { k: 'pike0', t: 'Boat hook', x: 'It has never seen a boat.', plus: 0, atk: 10, notch: false }, disc: 'pike', origin: 'Nobody', trades: [['Pike', 'Reach', 'Helpless up close'], ['Nobody', 'A fifth art at level ten', 'Nothing at all until then']] });
const gone = (x) => (x.name = 'OutOf\uE000ffice');
const late = (x) => ((x.weapon = { k: 'gavel2', t: 'Wicksteel gavel', x: 'It hums, and then it doesn\u2019t.', plus: 5, atk: 50, own: ['Clash.', 'Swing into his swing, and his blow is void.'] }), gone(x));
export default {
  many: {
    book: one('night', 'you'),
    ...Object.fromEntries(['hands', 'habits', 'oaths', 'people'].map((k) => [`book ${k}`, one('night', k)])),
    ...Object.fromEntries(['you', 'hands', 'habits', 'oaths', 'people'].map((k) => [`file ${k}`, one('day', k)])),
    'book monday': one('night', 'you', bare),
    'book empty': one('night', 'hands', bare),
    'book friday': one('night', 'hands', late),
    'book gone': one('night', 'you', gone),
    'file empty': one('day', 'people', bare),
  },
};

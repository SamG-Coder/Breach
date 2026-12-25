// Everything that needs a moment to be seen: fights in all their states, and what goes across the picture.
const night = { skin: 'night', mode: 'play' };
const calm = { danger: false, boss: undefined, oath: undefined, party: undefined, lock: undefined, near: 0 };
const say = (k, w, t, c) => ({ say: { n: 1, k, w, t, c } });
const base = (await import('./play.js')).default.hud;
const over = (more) => (t, w, h) => ({ ...base(t, w, h), hp: 118, br: 1, ...(typeof more === 'function' ? more(t, w, h) : more) });

export default {
  many: {
    calm: { ...night, hud: over({ ...calm, ot: 0, goal: { h: 'Landfall', t: 'Find the road to Tollbridge', n: '', at: [1100, 300, 212, 1100, 420] }, perks: [['quince', 'The Keeper\u2019s first clause', 1], ['tea', 'A thermos of tea', 2]], steady: 2 }), pic: 'meadow' },
    small: { ...night, pic: 'meadow', hud: over((t, w, h) => ({ ...calm, danger: true, near: 2, hp: 70, br: 0.4, ot: 0.35, lock: [w * 0.66, h * 0.58], foes: [{ i: 7, x: w * 0.66, y: h * 0.5, d: 6.2, hp: 0.7, lag: 0.8, co: 0.55, lvl: 1, n: 'Blot', w: true, open: false, t: true }], behind: [[2.8, 0.6]], answer: { t: -0.35, g: 'time', x: w * 0.44, y: h * 0.55 }, pops: [[w * 0.59, h * 0.42, 5, 'Weak side', 'weak', 0.16, 0.4]] })) },
    open: { ...night, pic: 'meadow', hud: over((t, w, h) => ({ ...calm, danger: true, ot: 0.8, lock: [w * 0.66, h * 0.58], foes: [{ i: 7, x: w * 0.66, y: h * 0.48, d: 6.2, hp: 0.7, lag: 0.8, co: 0, lvl: 1, n: 'Blot', open: true, t: true }], answer: { t: 0.02, g: 'letter', x: w * 0.44, y: h * 0.5 }, pops: [[w * 0.57, h * 0.36, 5, 'To the letter', 'letter', 0.2, 0.5]] })) },
    low: { ...night, hud: over({ hp: 23, br: 0.14, luck: 1, vow: { k: 'after', n: 'After you', left: 0.6, of: 40, broken: false }, ot: 1 }) },
    call: { ...night, hud: over((t) => ({ oath: { n: 'x', seals: ['cracked', 'known', 'known', 'unknown', 'torn'], call: { left: 4 - (t % 4), of: 4 } } })) },
    margin: { ...night, hud: over((t, w, h) => ({ ...calm, danger: true, ot: 0.3, margin: { n: 7, t: 'Two swings, then a breath.', x: w * 0.76, y: h * 0.24, to: [w * 0.575, h * 0.42], d: 'circle', k: 'know' } })) },
    asks: { ...night, pic: 'meadow', hud: over((t, w, h) => ({ ...calm, margin: { n: 3, t: 'Left knee?', x: w * 0.78, y: h * 0.42, to: [w * 0.665, h * 0.6], d: 'arrow', k: 'ask' } })) },
    wrong: { ...night, hud: over((t, w, h) => ({ ...calm, danger: true, margin: { n: 7, t: 'Two swings, then a breath.', x: w * 0.76, y: h * 0.24, to: [w * 0.575, h * 0.42], d: 'circle', k: t > 1 ? 'struck' : 'know' } })) },
    held: { ...night, hud: over((t, w, h) => ({ held: Math.min(0.96, t / 1.2), ring: [w * 0.5, h * 0.5] })) },
    eye: { ...night, hud: over((t, w, h) => ({ eye: { k: 'you', line: [w * 0.56, h * 0.29, w * 0.42, h * 0.56] } })) },
    swear: { ...night, hud: over({ swear: { k: 0.6, at: 1, rows: ['I give no ground', 'I drink nothing', 'After you', 'Not a scratch', 'By the bell'] } }) },
    overtime: { ...night, hud: over((t) => ({ oton: true, ot: Math.max(0.05, 0.75 - t / 12) })), events: [[0.1, { e: 'overtime', on: true }]] },
    // Voices, by night and by day.
    'say addie': { ...night, hud: over({ ...calm, ...say('addie', 'Addie', 'He crouches first. I have made a note.', false) }) },
    'say shout': { ...night, hud: over({ ...say('quiet', 'Big Quiet', 'MIND THE POLE!', true) }) },
    'say regards': { ...night, hud: over({ ...calm, ...say('regards', 'A man in a grey coat', 'Your parry is early. It\u2019s always early.', false) }) },
    'say hal': { ...night, hud: over({ ...say('hal', 'The Last Lamplighter', 'The lamps are lit. Go home.', false) }) },
    'say tallowgate': { ...night, hud: over({ ...calm, ...say('tallowgate', 'Tallowgate', 'We are retiring the Avenue to serve you better.', false) }) },
    'say bartleby': { skin: 'day', mode: 'walk', hud: { use: undefined, ...say('bartleby', 'Bartleby', 'WOULD PREFER NOT TO', false) } },
    // Events.
    breach: { ...night, hud: over({}), events: [[0.3, { e: 'breach', n: 3, t: 'The keeper shall raise no hand against one who carries a light.', by: 'The Last Lamplighter' }]] },
    overruled: { ...night, hud: over({}), events: [[0.3, { e: 'overruled', n: 1, x: 'Nobody has passed. Yet.' }]] },
    served: { ...night, hud: over({ ...calm }), events: [[0.3, { e: 'served' }]] },
    boss: { ...night, hud: over({ ...calm, boss: undefined }), events: [[0.3, { e: 'boss', n: 'The Last Lamplighter', s: 'Keeper of the Long Avenue', d: 9, odds: 'Relieved so far: nobody.' }], [0.4, { e: 'case', a: 'OutOfOffice', b: 'The Last Lamplighter' }]] },
    finding: { ...night, hud: over({ ...calm }), events: [[0.3, { e: 'finding', t: 'adjourned' }]] },
    region: { ...night, pic: 'meadow', hud: over({ ...calm }), events: [[0.3, { e: 'region', k: 'landfall', t: 'Landfall', x: 'Where everybody falls out', new: true }]] },
    world: { ...night, hud: over({ ...calm }), events: [[0.3, { e: 'world', t: 'The Last Lamplighter has been relieved of his oath', x: 'By OutOfOffice and three others', d: 8 }]] },
    tuesday: { skin: 'day', mode: 'walk', hud: { hush: true }, events: [[0.3, { e: 'day', t: 'TUESDAY' }]] },
    state: { ...night, hud: over({ ...calm }), events: [[0.3, { e: 'state', k: 'papercut', t: 'Paper cut', x: 'It drips until you sit by a light.', first: true }]] },
    seal: { ...night, hud: over({ ...calm }), events: [[0.2, { e: 'seal', n: 1, how: 'kept' }], [0.3, { e: 'seal', n: 2, how: 'broken' }], [0.4, { e: 'seal', n: 3 }]] },
    sentence: { ...night, hud: over({}), events: [[0.3, { e: 'sentence', words: ['Dash Cut', 'Crescent', 'Full Stop'], end: true }]] },
    art: { ...night, hud: over({}), events: [[0.3, { e: 'art', k: 'dashcut', n: 'Dash Cut', x: 'Through them, and out behind.', uses: 1 }]] },
    erase: { ...night, hud: over((t, w, h) => ({ ...calm, name: 'OutOfOf\uE000ice', hp: 60, danger: true, tags: [[w * 0.42, h * 0.45, 1, 'OutOfOffice'], [w * 0.62, h * 0.4, 1, 'wickwatcher']] })), events: [[0.3, { e: 'erase', d: 8 }]] },
    learn: { ...night, pic: 'meadow', hud: over({ ...calm }), events: [[0.2, { e: 'learn', k: 'move' }]] },
    'learn guard': { ...night, hud: over({}), events: [[0.2, { e: 'learn', k: 'guard' }]] },
    'learn day': { skin: 'day', mode: 'walk', events: [[0.2, { e: 'learn', k: 'use' }]] },
    // The silence before a great enemy: after a second everything that is written has to be gone.
    hush: { ...night, hud: over((t) => ({ hush: t > 1 && t < 4, hp: 40, perks: [['quince', 'The Keeper\u2019s first clause', 1]], tags: [[640, 300, 1, 'wickwatcher']], margin: { n: 1, t: 'Left knee?', x: 900, y: 300, to: [800, 420], d: 'arrow', k: 'ask' }, pops: [[700, 300, 5, 'Weak side', 'weak', 0.3, 0.4]] })), events: [[0.1, { e: 'seal', n: 1 }], [0.2, { e: 'state', k: 'papercut', t: 'Paper cut', x: 'It drips until you sit by a light.' }], [0.3, { e: 'toast', k: 'note', t: 'A note', x: 'That should not be here.' }], [0.4, { e: 'learn', k: 'lock' }]] },
    entry: { ...night, hud: over((t, w, h) => ({ pops: [[w * 0.5, h * 0.4, 5, 'Entry', 'entry', 0.5, 0.5]] })) },
    rule: { ...night, pic: 'meadow', hud: over({ ...calm, ot: 0 }), events: [[0.2, { e: 'card', k: 'rule', t: 'To the letter', x: 'The later you parry, the more it costs him.' }]] },
    level: { ...night, pic: 'meadow', hud: over({ ...calm, ot: 0 }), events: [[0.2, { e: 'card', k: 'level', t: 'Level 3', x: 'Three points' }]] },
    thing: { ...night, pic: 'meadow', hud: over({ ...calm, ot: 0 }), events: [[0.2, { e: 'thing', k: 'ash', t: 'Lamp ash', n: 2, x: 'Still warm.' }]] },
    label: { skin: 'day', mode: 'walk', hud: { use: undefined }, events: [[0.2, { e: 'card', k: 'rule', t: 'Rule 14', x: 'A nod counts as a signature.' }]] },
    posts: { ...night, hud: over({}), events: [[0.1, { e: 'post', by: 'wickwatcher', t: 'bring a light' }], [0.3, { e: 'post', by: 'fourlamps', t: 'is this REAL' }], [0.5, { e: 'post', by: 'Vantage', t: 'On my way.' }]] },
    eyes: { ...night, hud: over((t) => ({ close: { k: 0.5, n: 'Old Hal', foe: true } })) },
  },
};

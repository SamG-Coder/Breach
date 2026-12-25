const lines = [
  { i: 0, t: 5, text: 'Good morning. I\u2019ve brought slides.', taps: [[27, 33]], kind: 'single', offer: false, arm: 1.05, ring: true, glow: true },
  { i: 1, t: 10, text: 'This line goes up. That\u2019s good.', taps: [[26, 30]], kind: 'single', offer: false, arm: 1.05, ring: true, glow: true },
  { i: 2, t: 15, text: 'So you\u2019ll take the weekend shift?', taps: [[27, 32]], kind: 'single', offer: true, arm: 1.05, ring: false, glow: true },
];
export default {
  skin: 'day',
  up: true,
  hud: (t) => {
    const m = 3 + (t % 13);
    const l = lines.find((x) => x.t > m - 0.4) ?? lines[0];
    const left = l.t - m;
    return { goal: undefined, use: undefined, meet: { t: m, i: l.i, said: Math.min(1, Math.max(0, 1 - (left - 0.3) / 3)), in: left, arm: left < l.arm ? Math.min(1, (l.arm - left) * 2) : 0, ring: left < l.arm && left > 0 ? left / l.arm : undefined, mark: l.offer ? 'cross' : 'star', glint: left < 0.27 && left > 0, streak: 2, steady: 0.5 } };
  },
  answers: {
    meet: { day: 'tue', title: 'The Budget', by: 'gwen', len: 60, early: 0.4, late: 0.1, parry: 0.19, rule: 'A nod counts as a signature. If it would promise something, don\u2019t.', lines },
    'meet nod': (line, b) => (b.emit({ e: 'nod', i: 0, how: 'dot', g: 'letter', t: 0.05, word: 'On the dot.' }), true),
  },
};

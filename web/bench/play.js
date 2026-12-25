/** By night. Alone it is a fight at its busiest: three things at once are the most that should ever be there. */
export default {
  skin: 'night',
  mode: 'play',
  hud: (t, w = 1600, h = 900) => ({
    mood: 'battle', hum: { wind: 0.4 }, part: 'fri_night', step: 'one', day: 'Friday', real: false, place: 'World\u2019s End', time: '23:12', dark: true, name: 'OutOfOffice', sh: 0,
    goal: { h: 'World\u2019s End', t: 'Put out a lamp', n: '1/3', at: [w * 0.7, h * 0.36, 19, w * 0.7, h * 0.6] },
    hp: 84 - 20 * (t % 4 > 2), hpm: 118, br: 0.62 + 0.3 * Math.sin(t * 2), lvl: 22, xp: 0.4, points: 3, coin: 12, disc: 'longblade', draughts: 3, dcd: 0,
    arts: [{ k: 'dashcut', n: 'Dash Cut', cd: 0, ok: true, lvl: 2 }, { k: 'crescent', n: 'Crescent', cd: 0.45, ok: true, lvl: 1 }, { k: 'fullstop', n: 'Full Stop', cd: 0, ok: true, lvl: 1 }, { k: 'wickfire', n: 'Wickfire', cd: 0.8, ok: true, lvl: 1 }],
    ot: 0.62, oton: false, addie: 0, danger: true, luck: 0.7, head: 1.2,
    dial: [['goal', 0.4, 19], ['foe', 0.15, 8], ['friend', -0.6, 12], ['tear', 0.9, 60]], near: 1, first: 4.1,
    boss: { n: 'The Last Lamplighter', s: 'First of the six', hp: 0.62, lag: 0.7, co: 0.44, open: false, w: false, lvl: '\u2013' },
    oath: { n: 'The oath of the Long Avenue', seals: ['cracked', 'known', 'known', 'unknown', 'torn'] },
    party: [{ k: 'quiet', n: 'Big Quiet', hp: 0.3, up: true }, { k: 'regards', n: 'Kind Regards', hp: 0.8, up: true }],
    lock: [w * 0.56, h * 0.46],
  }),
};

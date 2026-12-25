// The map at three moments of the week, and by day. The land underneath comes from marches.js.
import { chart, roads } from './marches.js';

const NAMES = [['Landfall', -330, 360], ['Tollbridge', -130, 215], ['Threshold', 0, 20], ['Paperwood', -340, -230], ['The Cut', 0, -340], ['The Archive', 130, -520], ['The Long Avenue', 327, 75], ['World\u2019s End', 585, 112]];
const names = (...seen) => NAMES.map(([t, x, z]) => ({ k: 'name', x, z, t, on: seen.includes(t) }));
const people = [['quince', 'Mother Quince', -22, 34], ['joss', 'Joss Ferrow', 26, 40], ['pym', 'Corporal Pym', 78, 26], ['oona', 'Oona', -8, 4]].map(([who, t, x, z]) => ({ k: 'person', who, t, x, z, on: true }));
const inn = { k: 'inn', x: -36, z: 22, t: 'The bed by the window', s: 'Paid for with a promise.', on: true };
const goal = (x, z, t) => ({ k: 'goal', x, z, t, on: true });
const base = { x0: -680, z0: -680, side: 1360, inside: false };
const night = { goal: undefined, boss: undefined, oath: undefined, party: undefined, danger: false, near: 0, lock: undefined, mood: 'landfall' };
const [first, second, wood, moor, north] = roads;
/** From where two roads meet, on along the second. */
const on = (r, [x, z]) => r.slice(r.reduce((a, p, i) => (Math.hypot(p[0] - x, p[1] - z) < Math.hypot(r[a][0] - x, r[a][1] - z) ? i : a), 0));

const monday = { ...base, x: -258, z: 157, yaw: -0.95, marks: [...names('Landfall', 'The Long Avenue', 'World\u2019s End'), goal(-130, 215, 'Cross the bridge')], trail: first.slice(0, 42), t: 'The road to Tollbridge', sub: 'It is getting dark.' };
const thursday = {
  ...base, x: 88, z: -498, yaw: -2.4,   marks: [...names('Landfall', 'Tollbridge', 'Threshold', 'Paperwood', 'The Cut', 'The Archive', 'The Long Avenue', 'World\u2019s End'), ...people, inn, goal(130, -520, 'Go home before they lock up'), { k: 'tear', x: -210, z: 330, t: 'A tear in the sky', s: 'Something is coming out of it.', on: true }],
  trail: [...first, ...second, ...wood, ...moor.slice(0, -4), ...on(north, [40, -450]).slice(0, -5)], t: 'The moor', sub: 'The Archive has closed. So has the sky.',
};
const go = (skin, m, name = 'OutOfOffice', hud = {}) => ({
  skin, hud: { ...(skin === 'day' ? { use: undefined, tags: undefined } : night), name, ...hud }, window: 'map', answers: { map: m },
  before: (app) => {
    app.game.chart = (n) => chart(n);
    app.h = { m: 'walk', real: skin === 'day', name, goal: hud.goal };
    app.dress();
  },
});
export default {
  many: {
    map: go('night', monday, 'OutOfOffice', { goal: { h: 'Tollbridge', t: 'Get across the bridge before it is dark', n: '' } }),
    'map thursday': go('night', thursday, 'OutOf\uE000ffice', { goal: { h: 'The Archive', t: 'Go home before they lock up', n: '' } }),
    'map day': go('day', { ...thursday, inside: true, gone: undefined, x: 5000, z: 5000, t: 'Breach Notices', sub: '' }, 'Sam'),
    'map inside': go('night', { ...thursday, inside: true, gone: undefined, x: 5000, z: 5000, t: 'The Archive', sub: '' }),
  },
};

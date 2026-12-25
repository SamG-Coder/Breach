const fight = {
  kind: 'morning', day: 'TUESDAY', x: 'The palm still tingles.', rows: [],
  panels: [
    { i: 0, sfx: '', t: 'All lit. Good.', at: [0.56, 0.35], big: false, tilt: 0, ink: 'now', share: 0.2 },
    { i: 1, sfx: 'DONG', t: '', at: [0.5, 0.45], big: true, tilt: 7, ink: 'now', share: 0.47 },
    { i: 2, sfx: '', t: 'Forty-seven seconds.', at: [0.45, 0.6], big: false, tilt: 3, ink: 'now', share: 0.2 },
    { i: 3, sfx: '', t: 'Served.', at: [0.5, 0.5], big: false, tilt: 0, ink: 'now', share: 0.13 },
  ],
};
const calm = {
  kind: 'morning', day: 'THURSDAY', x: 'He will be gone on Friday. He doesn\u2019t know.', rows: [],
  panels: [
    { i: 0, sfx: '', t: 'He does it because it is his job.', at: [0.5, 0.4], big: true, tilt: 0, ink: 'now', share: 0.48 },
    { i: 1, sfx: '', t: '', at: [0.4, 0.5], big: false, tilt: 0, ink: 'memory', share: 0.2 },
    { i: 2, sfx: 'HSS', t: '', at: [0.6, 0.5], big: false, tilt: 0, ink: 'now', share: 0.2 },
    { i: 3, sfx: '', t: '', at: [0.5, 0.5], tilt: 0, ink: 'now', pair: 'nell' },
    { i: 4, sfx: '', t: '05:30', at: [0.5, 0.3], big: false, tilt: 0, ink: 'now', share: 0.13 },
  ],
};
const credits = {
  kind: 'credits', day: '', x: '',
  panels: fight.panels.map((p) => ({ ...p, sfx: '', t: '' })),
  rows: [['Players who have stayed until morning', '1'], ['Read the terms', 'Sam'], ['By day'], ['Signs everything', 'Dominic Varga'], ['The next desk', 'Nell Adeyemi'], ['Intern', 'Tam L.'], ['Lights', 'Halvard Lindqvist'], ['By night'], ['An Addendum', 'Addie'], ['On duty, until this morning', 'Old Hal']],
};
const it = { skin: 'night', mode: 'play', up: true, window: 'page' };
export default {
  many: {
    page: { ...it, answers: { page: fight } },
    'page calm': { ...it, answers: { page: calm } },
    'page credits': { ...it, answers: { page: credits } },
  },
};

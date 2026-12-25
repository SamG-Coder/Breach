const five = {
  n: 'The oath of the Long Avenue', who: 'hal', by: 'the Last Lamplighter',
  clauses: [
    { n: 1, t: 'While one lamp burns, the keeper shall not fall.', s: 'cracked', case: 5 },
    { n: 2, t: 'The keeper shall let no lamp stand dark.', s: 'known', case: 10 },
    { n: 3, t: 'The keeper shall raise no hand against one who carries a light.', s: 'known', case: 8 },
    { n: 4, t: '', s: 'unknown' },
    { n: 5, t: 'This oath ends when', s: 'torn' },
  ],
};
const night = { skin: 'night', mode: 'play', up: true, window: 'oath' };
export default {
  many: {
    oath: { ...night, answers: { oath: { ...five, call: { left: 9.5, of: 12 }, hint: 'He has just raised the pole. At what?' }, 'oath call': true } },
    'oath toll': { ...night, answers: { oath: { n: 'The terms of Tollbridge', who: 'toll', by: 'the Toll Keeper', clauses: [{ n: 1, t: 'None shall pass who has not paid.', s: 'known' }, { n: 2, t: 'The Keeper shall strike no one before the bell.', s: 'known' }], call: { left: 2.4, of: 12 }, hint: 'Something has just rung.' }, 'oath call': true } },
    'oath read': { ...night, answers: { oath: { ...five, clauses: five.clauses.map((c, i) => (i === 3 ? { n: 4, t: 'The keeper shall not leave the Avenue.', s: 'harmless', case: 2 } : c)) } } },
  },
};

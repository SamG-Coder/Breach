const rows = [
  { k: 'nell', who: 'nell', n: 'Nell', t: 'I have two sandwiches and a drawing of a bridge.', tonight: 'The Toll Keeper\u2019s first clause is known.' },
  { k: 'tam', who: 'tam', n: 'Tam', t: 'okay so I made a LIST of everything that pokes', tonight: 'Weak sides are marked, three times.' },
  { k: 'dom', who: 'dom', n: 'Dom', t: 'Coffee. It is terrible. Kind regards.', tonight: 'Steady hands: two parries forgive you.' },
];
export default {
  many: {
    slots: { skin: 'day', up: true, mode: 'walk', answers: { slots: { title: 'Lunch', x: 'Half an hour. One thing.', rows }, 'slots pick': true } },
    'slots four': { skin: 'day', up: true, window: 'slots', mode: 'walk', answers: { slots: { title: 'After five', x: 'Whom do you help get ready?', rows: [...rows, { k: 'halvard', who: 'halvard', n: 'Halvard', t: 'Somebody has to hold the ladder.', tonight: 'One lamp more on the way back.' }] }, 'slots pick': true } },
    'slots two': { skin: 'day', up: true, window: 'slots', mode: 'walk', answers: { slots: { title: 'A coffee', x: 'Ten minutes.', rows: [{ k: 'gwen', who: 'gwen', n: 'Gwen', t: 'Would you look at my slides? There are only ninety.', tonight: 'You keep a straight face: enemies notice you later.' }, { k: 'bea', who: 'bea', n: 'Bea', t: 'I need a witness. It is only a cake.', tonight: 'A thermos of tea: one draught that can be shared.' }] }, 'slots pick': true } },
  },
};

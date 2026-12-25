const open = {
  day: 'tue', i: 0, of: 3, motto: 'Count again. Then ask what is being counted.', new: { k: 'halvard', t: 'Behind the radiator. Hardly used.' },
  id: '4', kind: 'case', title: 'Thirteen on the Ferry', deed: 'Harbour licence. The town and Captain Moss.',
  clauses: [
    { n: 1, t: 'The ferry carries at most twelve passengers.', why: 'Twelve passengers. The captain isn\u2019t one of them. He works there.' },
    { n: 2, t: 'The ferry leaves exactly on the hour.' },
    { n: 3, t: 'The captain wears the cap during every crossing.' },
  ],
  letter: ['I counted thirteen people on board: twelve passengers and the captain, with his cap on.', 'We left at 14:04, because a man was running along the pier with a birthday cake.', 'The captain asked for a show of hands.', 'It was unanimous.', 'Please be kind.', 'It was a very good cake.'],
  from: 'A passenger', can: { kept: true, mark: false, cover: true }, t: 12.4, coffee: 'steaming', marked: [], ruler: null, tries: 1, state: 'open', time: '10:20',
};
const solved = { ...open, state: 'solved', answer: 2, why: '14:04 isn\u2019t on the hour, not even for cake.', proof: [[1, 0, 16]], seals: [true, true, false], paid: 14, said: { k: 'dom', w: 'Dom', t: 'Breach, by four minutes. Add a note that we would have raised our hands too.' }, last: false };
export default {
  skin: 'day',
  up: true,
  answers: {
    desk: open,
    'desk stamp': (line, b) => {
      const n = +line.split(' ')[2];
      b.emit({ e: 'stamp', ok: n === 2, n, red: n > 0 });
      return n === 2 ? solved : open;
    },
    'desk next': (line, b) => ((b.up = null), true),
  },
};

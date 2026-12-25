const say = (k, w, t, p, more = {}) => ({ mode: 'talk', skin: 'day', hud: { goal: undefined, use: undefined, tags: undefined, talk: { n: 4, k, w, t, c: 99, d: true, p: p ?? [], wait: false }, ...more } });
export default {
  many: {
    talk: say('dom', 'Dom', 'Leave that. It\u2019s load-bearing.', ['It\u2019s a folder.', 'Of course.']),
    'talk nell': say('nell', 'Nell', 'Two sandwiches. One is yours. Say nothing.'),
    'talk hal': { ...say('hal', 'Old Hal', 'She will be along. They keep her late on Fridays, and I said I would leave the lamps on.'), skin: 'night' },
    'talk quiet': { ...say('quiet', 'Big Quiet', 'YOU THERE! WITH THE HAND! CAN YOU CARRY HALF A DOOR?', ['I can try.', 'Which half?', 'No.']), skin: 'night' },
    'talk addie': { ...say('addie', 'Addie', 'You didn\u2019t read it, did you. Nobody does. I\u2019m coming along *anyway*.'), skin: 'night' },
    'talk tallowgate': { ...say('tallowgate', 'Tallowgate', 'We are thrilled to announce that the Avenue will be retired on Friday at midnight. Nobody was using the end of it.'), skin: 'night' },
    'talk bartleby': say('bartleby', 'Bartleby', 'WOULD PREFER NOT TO'),
    'talk you': { ...say('you', '', 'He knows my name. Not the one I gave him.'), skin: 'night' },
  },
};

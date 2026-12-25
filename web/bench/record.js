const monday = {
  night: 'Monday', n: 1,
  rows: [['Blots turned back', '7'], ['Blows met with steel', '4'], ['Clauses broken', '1'], ['Lasted against the Lamplighter', '0:47']],
  habits: [['Late dodges', 9], ['Parries', 4], ['Read before hitting', 2]],
  offers: [
    { k: 'slipstream', n: 'Slipstream', art: false, x: 'A late dodge makes you faster for a while.', why: 'You dodged late nine times.' },
    { k: 'redpen', n: 'Red Pen', art: false, x: 'The weak side of whoever you look at is marked.', why: 'You aim. Mostly.' },
    { k: 'dashcut', n: 'Dash Cut', art: true, x: 'Through them, and out behind them.', why: 'You never stand still.' },
  ],
  kept: null,
  posts: [{ by: 'fourlamps', t: 'somebody LASTED tonight. grey hair, two swords', n: 212 }, { by: 'wickwatcher', t: 'forty-seven seconds is not lasting, it is a start. bring a light', n: 1804 }, { by: 'soup_at_the_queue', t: 'saw it. he HESITATED', n: 96 }, { by: 'tallowgate', t: 'We are aware that the Lamplighter may appear to hesitate. This will be fixed.' }],
  lvl: [1, 4], coin: 37,
};
const long = {
  ...monday, night: 'Thursday',
  rows: [['Ushers shown out', '1204'], ['Blows met with steel, to the letter', '31'], ['Clauses broken', '4'], ['Pages the Registrar will miss', '212'], ['Longest without being hit', '12:47']],
  habits: [['Perfect parries', 31], ['Sentences', 17], ['Draughts not drunk', 3]],
  offers: [{ k: 'countersign', n: 'Countersign', art: false, x: 'A late parry answers by itself, and costs whoever struck as much as a heavy blow would.', why: 'Thirty-one times to the letter. Somebody taught you well.' }, { k: 'paperstorm', n: 'Paper Storm', art: true, x: 'Everything around you is in the air, and sharp.', why: 'You like them in a crowd.' }, { k: 'quickdraught', n: 'Quick Draught', art: false, x: 'You drink while you walk.', why: 'Three left. Three!' }],
  lvl: [17, 20], coin: 1240,
};
export default {
  many: {
    record: { skin: 'night', up: true, mode: 'play', answers: { record: monday, 'record keep': true } },
    'record long': { skin: 'night', up: true, window: 'record', mode: 'play', answers: { record: long, 'record keep': true } },
  },
};

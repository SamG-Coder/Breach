const rows = [
  { k: 'tam', w: 'Tam', me: false, t: 'did you SEE the clip' },
  { k: 'tam', w: 'Tam', me: false, t: 'the one who got Served' },
  { k: 'you', w: 'Sam', me: true, t: 'Which clip?' },
  { k: 'tam', w: 'Tam', me: false, t: 'WHICH CLIP. there is one clip. I have seen it forty-one times and I am not even in it' },
  { k: 'tam', w: 'Tam', me: false, t: 'grey hair two swords. forty-seven seconds!!' },
];
let n = 2;
const chat = () => ({ app: 'chat', title: 'Tam L.', at: '8:12', rows: rows.slice(0, n), answers: n >= rows.length ? ['Never heard of them.', 'Two swords, you say.'] : [], more: n < rows.length });
const it = { skin: 'day', mode: 'walk', up: true, window: 'phone' };
export default {
  many: {
    phone: { ...it, answers: { phone: chat, 'phone next': () => (n++, chat()), 'phone answer': (line) => (rows.push({ k: 'you', w: 'Sam', me: true, t: ['Never heard of them.', 'Two swords, you say.'][+line.split(' ')[2]] }), (n = rows.length), { ...chat(), answers: [] }) } },
    'phone boards': { ...it, answers: { phone: { app: 'boards', title: 'Why nobody has relieved the Lamplighter', at: '8:03', rows: [{ k: 'x', w: 'fourlamps', n: 1204, t: 'he is scripted. nobody can win. it is a cutscene with a health bar' }, { k: 'x', w: 'rainy_day_theory', n: 311, t: 'RAIN. he is weaker when it rains. source: I was wet' }, { k: 'x', w: 'soup_at_the_queue', n: 87, t: 'put out every lamp at once. somebody should try' }, { k: 'wick', w: 'wickwatcher', n: 3, t: 'his story has an ending. it was cut. I can prove it' }], answers: [], more: false } } },
    'phone clip': { ...it, answers: { phone: { app: 'clip', title: 'Vantage v. the Last Lamplighter', at: '7:58', rows: [{ k: 'x', w: 'Seen', t: '41 times.' }, { k: 'vantage', w: 'Vantage', n: 88210, t: 'seventy seconds. a record. I meant to lose' }], answers: [], more: false } } },
    'phone news': { ...it, answers: { phone: { app: 'news', title: 'Tonight in the Marches', at: '8:15', rows: [{ w: 'Known issues', t: 'None of the six can be relieved. This is intended.' }, { w: 'Improvements', t: 'Fixed an issue where the Lamplighter hesitated.' }, { w: '', t: 'We are retiring the Avenue on Friday at midnight, to serve you better. Nobody was using the end of it.' }], answers: [], more: false } } },
    'phone post': { ...it, skin: 'night', mode: 'play', answers: { phone: { app: 'post', title: 'What he said to me', at: '23:41', offers: [['a stranger', '500'], ['Vantage', '5,000'], ['Vantage', 'Name your price']], free: true } } },
    'phone friday': { ...it, skin: 'night', mode: 'play', answers: { phone: { app: 'post', title: 'What he said to me', at: '23:41', offers: [], free: true } } },
  },
};

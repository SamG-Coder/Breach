/** By day, at the office. */
export default {
  skin: 'day',
  mode: 'walk',
  hud: (t, w = 1600, h = 900) => ({
    mood: 'office', hum: { office: 0.5, rain: 0.2 }, part: 'mon_day', step: 'desk', day: 'Monday', real: true, place: 'Breach Notices', time: '9:40', dark: false, name: 'Sam', sh: 0, pay: 12, slots: [1, 1],
    goal: { h: 'Monday', t: 'Sit down at your desk', n: '', at: [w * 0.55, h * 0.6, 4.2, w * 0.55, h * 0.72] },
    use: [w * 0.55, h * 0.62, 'Sit down at', 'your desk'],
    tags: [[w * 0.27, h * 0.36, 1, 'Nell'], [w * 0.79, h * 0.34, 1, 'Dom']],
  }),
};

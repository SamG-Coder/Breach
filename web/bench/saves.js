const text = (more) => `v=1\n${more}\n`;
/** A photo that nobody has taken: two flat shapes. */
const photo = (coat, hair, skin) => {
  const c = document.createElement('canvas');
  [c.width, c.height] = [240, 264];
  const g = c.getContext('2d');
  const oval = (col, x, y, rx, ry) => {
    g.fillStyle = col;
    g.beginPath();
    g.ellipse(x, y, rx, ry, 0, 0, 7);
    g.fill();
  };
  g.fillStyle = '#c9d6d4';
  g.fillRect(0, 0, 240, 264);
  oval(coat, 120, 280, 104, 84);
  oval(hair, 120, 104, 66, 72);
  oval(skin, 120, 124, 50, 60);
  oval(hair, 120, 70, 60, 30);
  return c.toDataURL('image/jpeg', 0.8);
};
const all = {
  slot: 0,
  save: { text: text('name=Sam\nhandle=OutOfOffice\nlvl=9\nday=Tuesday'), name: 'Sam', handle: 'OutOfOffice', lvl: 9, day: 'Tuesday', quest: 'Tuesday night: Pages', at: 'Paperwood', secs: 5120, when: Date.now() - 4e6 },
  'save.photo': photo('#4f8f88', '#17161f', '#b77f5a'),
  save2: { text: text('name=Maximiliane-Rose\nhandle=Notwithstanding\nlvl=22\nday=Friday'), name: 'Maximiliane-Rose', handle: 'Notwithst\uE000nding', lvl: 22, day: 'Friday', quest: 'Friday night: Staying until morning', at: 'World\u2019s End', secs: 9120, when: Date.now() - 4e8 },
};
export default {
  many: {
    saves: { skin: 'night', alone: true, arg: 'load', saves: all },
    'saves new': { skin: 'night', alone: true, window: 'saves', arg: 'new', saves: { ...all, save3: { ...all.save, name: 'Jo', handle: 'Jo', when: Date.now() - 9e7 } } },
    sure: { skin: 'night', alone: true, arg: { title: 'Throw Sam\u2019s week away?', text: 'There is no way back, unless you have taken it along as a code.', yes: 'Throw it away', go() {} } },
    code: { skin: 'night', alone: true, arg: { save: all.save } },
    credits: { skin: 'night', alone: true },
  },
};

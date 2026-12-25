const day = { skin: 'day', mode: 'walk', up: true, window: 'read' };
const night = { skin: 'night', mode: 'play', up: true, window: 'read' };
const P = (more) => ({ answers: { read: { sign: '', more: false, ...more }, 'read tick': true } });
export default {
  many: {
    read: { ...day, ...P({ skin: 'letter', title: 'You have won!', body: ['Congratulations! You did not enter our wellness raffle, and yet here we are.', 'Enclosed: one visor. It has been set up in your name. It has also been worn once, by Facilities.', 'Please lie down before use. Tallowgate accepts no liability for anything, including this sentence.'], sign: 'People & Wellbeing' }) },
    'read file': { ...day, ...P({ skin: 'file', title: 'Lindqvist v. Tallowgate', body: ['Filed three years ago. Nobody has signed for it.', 'The Avenue was given an ending, and the ending was delivered. It has been cut without a word to the person who wrote it.', 'I do not ask for money. I ask that somebody reads it out.'], sign: 'H. Lindqvist' }) },
    'read terms': { ...night, pic: 'dark', ...P({ skin: 'terms', title: 'Terms of Service', body: ['\u00a7 41.2 By falling, you agree to land.', '\u00a7 41.3 The terms run past, as terms do. Here, for the first time in anybody\u2019s memory, they stop.'], tick: { t: 'I have actually read this.', on: true } }) },
    'read board': { ...night, pic: 'meadow', ...P({ skin: 'board', title: 'Terms of Tollbridge', body: ['1. None shall pass who has not paid.', '2. The Keeper shall strike no one before the bell.', 'The bell is under maintenance. The bell is always under maintenance.'], sign: 'The Keeper' }) },
    'read card': { ...night, ...P({ skin: 'card', title: 'Kind Regards', body: ['Your parry is early. It is always early.', 'Nothing personal.'] }) },
    'read note': { ...day, ...P({ skin: 'note', title: '', body: ['They stop at the kerb. ALL of them. Look at the feet.', 'nine thousand footprints!!'], sign: 'Tam' }) },
    'read poster': { ...day, ...P({ skin: 'poster', title: 'BREACH', body: ['Eleven million players. Six who cannot be relieved. One Avenue, open until Friday.'], sign: 'Tallowgate' }) },
    'read oath': { ...night, ...P({ skin: 'oath', title: 'The oath of the Long Avenue', body: ['1. While a lamp burns on the Avenue, its keeper shall not fall.', '2. The keeper shall let no lamp stand dark.', '3. The keeper shall raise no hand against one who carries a light.', '4. The keeper shall not leave the Avenue.', '5. This oath ends when'] }) },
    'read register': { ...day, ...P({ skin: 'register', title: 'The Signatories', body: ['The Last Lamplighter. Relieved.', 'The Tidewright.', 'The Unmaker of Maps.', 'The Quiet Choir.', 'The Weigher.', 'OutOfOf\uE000ice.'], rows: [['The key', 'kept'], ['I\u2019ll be there', 'kept'], ['To the last one', 'kept'], ['I\u2019ll be early', 'broken'], ['I\u2019ll fold you again', 'kept']], sign: 'bound by conduct' }) },
  },
};

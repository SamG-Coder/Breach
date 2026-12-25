// The places of the Marches as somebody draws them who has been there: small, in brown ink, with a little water colour.
// 120 by 100, and the place itself is at 60, 78. Lines have a length of 1, so that they can be drawn while one looks.
const INK = '#3b2c20';
const line = (d, w = 1.9) => `<path class="ln" pathLength="1" d="${d}" fill="none" stroke="${INK}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"/>`;
const wash = (d, fill, a = 1) => `<path class="fl" d="${d}" fill="${fill}"${a < 1 ? ` opacity="${a}"` : ''}/>`;
/** Colour first, never quite inside of its line. */
const both = (d, fill, w) => `${wash(d, fill)}${line(d, w)}`;
const dots = (list, r, fill) => list.map(([x, y]) => `<circle class="fl" cx="${x}" cy="${y}" r="${r}" fill="${fill}"/>`).join('');
const PAPER = '#f7efdf';
const SLATE = '#8fa1a8';
const LAMP = '#f2b14c';

/** One post of the Avenue, its foot at 0, 0. */
export const post = (x, y, k = 1, lit = true) => `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) scale(${k})">${lit ? wash('M-9-26a9 9 0 1 0 18 0a9 9 0 1 0-18 0', LAMP, 0.35) : ''}${line('M0 0V-20', 1.8)}${both('M-3.600-20H3.600L4.800-29H-4.800ZM-5.600-29H5.600L0-34Z', lit ? LAMP : '#6b6257', 1.5)}</g>`;
export const cypress = (x, y, k = 1) => `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) scale(${k})">${both('M-4 0C-7-9-4-22 0-31 4-22 7-9 4 0Z', '#5d6b52', 1.5)}</g>`;

export const PLACES = {
  // Splinters of another sky, stuck in a meadow.
  Landfall: {
    r: 165,
    art: () => `${wash('M4 82C20 74 40 78 60 76S104 74 116 82 96 92 60 92 0 90 4 82Z', '#d9b45f', 0.75)}
      ${both('M44 80 36 34 50 4 63 28 60 82Z', '#34386b')}${wash('M50 4 63 28 60 82 54 81 53 30Z', '#22244a')}${both('M74 82 78 46 90 32 98 54 92 83Z', '#3d4379')}${wash('M90 32 98 54 92 83 87 82 89 52Z', '#262a55')}${both('M16 82 12 60 22 48 30 64 29 82Z', '#3d4379')}
      ${dots([[46, 26], [50, 46], [44, 58], [49, 16], [84, 54], [86, 68], [21, 62], [22, 72], [52, 66]], 1.1, '#fff')}${line('M40 84l-3-7M66 85l3-8M70 86l1-6M34 86l1-6M100 86l3-7M8 86l-1-6M104 88l1-5')}${dots([[37, 75], [70, 78], [35, 78], [104, 77], [6, 78], [64, 88], [24, 88], [84, 89]], 2.2, '#c8452c')}`,
  },
  // One stone bridge, and a tollhouse that looks at one.
  Tollbridge: {
    r: 125,
    art: () => `${wash('M2 88C30 80 40 84 60 82S100 86 118 84V94H2Z', '#9fbcc2', 0.8)}${both('M2 60C30 50 90 50 118 60V72H96C92 88 78 92 60 92S28 88 24 72H2Z', '#d8cbb0')}${wash('M27 76C32 66 44 62 60 62S88 66 93 76C90 88 76 92 60 92S30 88 27 76Z', '#7d9aa3')}${line('M27 74C32 64 44 60 60 60S88 64 93 74')}${line('M34 66l-5-8M48 61l-3-9M60 60V51M72 61l3-9M86 66l5-8', 1.3)}${line('M36 82q6-3 12 0M58 86q6-3 12 0M66 78q5-3 10 0', 1.3)}
      ${both('M8 56V26H34V53C24 54 14 55 8 56Z', PAPER)}${both('M4 27 21 8 38 27Z', '#b0563b')}${both('M17 40h8v13.500l-8 .8Z', '#5a4433', 1.4)}${dots([[14, 33], [28, 33]], 2, INK)}${line('M21 8V2')}${both('M17 2h8l-2-5h-4Z', LAMP, 1.4)}
      ${line('M36 48 80 20', 4.4)}<path class="fl" d="M38 46.700 80 20" stroke="${PAPER}" stroke-width="2" stroke-dasharray="6 6" fill="none"/>`,
  },
  // Terraces under a colossal broken wall, and lanterns wherever there is a string.
  Threshold: {
    r: 150,
    art: () => `${both('M4 76V30L12 25 17 31 26 17 34 22 41 13 52 20 62 11 73 20 81 15 89 27 96 24 104 38 112 36 116 46V76Z', '#cbbd9f')}${wash('M60 14 73 20 81 15 89 27 96 24 104 38 112 36 116 46V76H88C90 52 80 38 60 36Z', '#a8987a')}${both('M34 77V52C36 36 48 30 60 30S84 36 86 52V77Z', PAPER)}${line('M10 42h10M8 54h9M14 64h10M98 52h9M94 64h12M24 34h8M92 40h7', 1.3)}
      ${both('M14 88V68H34V88Z', PAPER)}${both('M10 69 24 56 38 69Z', '#4f7c86')}${both('M44 90V66H70V90Z', PAPER)}${both('M40 67 57 51 74 67Z', '#b0563b')}${both('M80 88V70H102V88Z', PAPER)}${both('M76 71 91 58 106 71Z', '#4f7c86')}${both('M53 90V77h8V90ZM21 88V78h6V88ZM88 88V79h6V88Z', '#5a4433', 1.3)}
      ${line('M36 52C46 60 74 60 85 51', 1.2)}${dots([[43, 56], [52, 58.5], [61, 58.8], [70, 57.6], [79, 54.8]], 2.3, LAMP)}${line('M4 92C30 88 90 88 118 92', 1.5)}`,
  },
  // Birches whose leaves are pages.
  Paperwood: {
    r: 165,
    art: () => {
      const tree = (x, y, h, lean) => `${both(`M${x - 3} ${y}C${x - 3} ${y - h * 0.5} ${x - 2 + lean} ${y - h * 0.8} ${x - 1 + lean} ${y - h}H${x + 2 + lean}C${x + 3 + lean} ${y - h * 0.8} ${x + 4} ${y - h * 0.5} ${x + 4} ${y}Z`, PAPER, 1.5)}${line(`M${x - 2} ${y - h * 0.22}h4M${x} ${y - h * 0.42}h4M${x - 1 + lean * 0.5} ${y - h * 0.6}h4`, 2)}`;
      const leaf = (x, y, a, c) => `<g transform="translate(${x} ${y}) rotate(${a})">${both('M-5.500-4H5.500V4H-5.500Z', c, 1.2)}<path class="ln" pathLength="1" d="M-3.200-1.500H3M-3.200 1.500H1" stroke="${INK}" stroke-width=".8" fill="none"/></g>`;
      return `${tree(26, 86, 58, 3)}${tree(46, 90, 72, -2)}${tree(68, 88, 64, 4)}${tree(90, 86, 54, -3)}
        ${[[18, 26, -18], [32, 18, 12], [40, 32, -30], [24, 40, 34], [52, 12, -8], [60, 24, 22], [46, 22, 40], [72, 16, -24], [80, 28, 10], [66, 36, -14], [92, 24, 30], [98, 38, -20], [86, 42, 18], [12, 38, 8], [58, 40, -38]].map(([x, y, a], i) => leaf(x, y, a, i % 3 ? '#f3e6c4' : '#e4bf66')).join('')}${leaf(108, 60, 26, '#f3e6c4')}${leaf(10, 66, -30, '#e4bf66')}${line('M14 92q46-6 92 0', 1.5)}`;
    },
  },
  // A slice out of a red table, and cloth across it.
  'The Cut': {
    r: 135,
    art: () => `${both('M4 90V26C14 18 30 20 42 16L46 40 41 62 47 90Z', '#c57550')}${both('M116 90V24C104 20 90 22 78 17L73 38 79 60 72 90Z', '#b4613f')}${wash('M42 16 46 40 41 62 47 90H34C38 66 30 48 34 18Z', '#8f4a30')}${wash('M78 17 73 38 79 60 72 90H80C86 66 78 42 86 20Z', '#8f4a30')}
      ${line('M5 40q18-4 38-2M4 54q20-3 39-1M4 69q22-4 40-1M116 38q-20-5-41-1M116 52q-18-4-39-1M116 68q-20-4-41-1', 1.4)}${both('M44 28C54 38 66 38 76 27L75 33C66 43 54 43 45 34Z', '#d9c9a4', 1.5)}${both('M50 38l3 9 3-8ZM62 39l4 8 2-9Z', '#4f7c86', 1.2)}${line('M52 92q8-4 16 0', 1.5)}`,
  },
  // A gate that goes down.
  'The Archive': {
    r: 120,
    art: () => `${both('M22 72V30L60 10 98 30V72Z', '#c9c2b2')}${wash('M60 10 98 30V72H84V34Z', '#a39b8a')}${line('M22 30H98M28 36H92', 1.6)}${both('M42 78V46C42 38 50 34 60 34S78 38 78 46V78Z', '#2e2a33')}${both('M27 72V38h7V72ZM86 72V38h7V72Z', PAPER, 1.5)}
      ${both('M36 78H84L90 84H30ZM30 84H90L97 91H23Z', '#ded5c2', 1.5)}${both('M48 26q12-8 24 0-12 6-24 0Z', PAPER, 1.4)}${dots([[60, 25.5]], 2, INK)}${line('M54 56h12M54 63h12', 1.2)}${line('M12 90l-3-8M16 91l1-9M104 90l3-8M108 92l5-6', 1.4)}`,
  },
  // The Avenue itself runs across the sheet, see map.js.
  'The Long Avenue': { r: 85, along: [[95, 40], [560, 110]] },
  // Here it stops.
  'World\u2019s End': {
    r: 120,
    art: () => `${wash('M40 92C70 84 92 88 118 84V98H36Z', '#9fbcc2', 0.8)}${both('M6 74C6 64 24 60 44 60S82 64 82 74 64 88 44 88 6 84 6 74Z', '#d8cbb0')}${line('M16 74C16 68 28 65 44 65S72 68 72 74 60 83 44 83 16 80 16 74Z', 1.3)}${both('M80 68 100 65 103 70 99 73 104 77 81 80Z', '#cbbd9f')}${line('M108 72l4 1M106 79l5 2', 2.2)}${line('M88 67l1 12M95 66l1 12', 1.2)}
      ${post(44, 74, 1.5)}${post(14, 66, 0.72)}${post(74, 66, 0.72)}${line('M58 95q8-4 16 0M88 93q8-4 16 0', 1.3)}`,
  },
};
// The core writes it with a straight stroke.
PLACES["World's End"] = PLACES['World\u2019s End'];

/** The star that says where north is. At 0, 0, and 100 from the middle to the tip. */
export const rose = `<g class="rose"><circle r="58" fill="none" stroke="${INK}" stroke-width="1.600"/><circle r="52" fill="none" stroke="${INK}" stroke-width=".8"/>
  ${[45, 135, 225, 315].map((a) => `<g transform="rotate(${a})"><path d="M0-62 9-9 0 0Z" fill="${INK}"/><path d="M0-62-9-9 0 0Z" fill="${PAPER}" stroke="${INK}" stroke-width="1.200"/></g>`).join('')}
  ${[90, 180, 270, 0].map((a) => `<g transform="rotate(${a})"><path d="M0-92 13-13 0 0Z" fill="${a ? INK : '#a8391f'}"/><path d="M0-92-13-13 0 0Z" fill="${PAPER}" stroke="${INK}" stroke-width="1.400"/></g>`).join('')}
  <circle r="5" fill="${PAPER}" stroke="${INK}" stroke-width="1.600"/><path d="M0-124c7 8 10 12 10 18a10 10 0 0 1-20 0c0-6 5-9 10-18Z" fill="${LAMP}" stroke="${INK}" stroke-width="1.600"/></g>`;

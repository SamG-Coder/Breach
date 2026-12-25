// Everybody, as Nell draws them in the margin when she is supposed to be listening: one pen, and one or two
// felt tips that never quite meet the line. 100 by 110, always on paper.
// When there is a real picture of somebody (the badge photo is one), it takes the place of the drawing.
import { esc } from './parts.js';

const INK = '#1b1c28';
/** Felt tip first, a little beside the line, and then the pen. */
const felt = (color, d) => `<path fill="${color}" d="${d}"/>`;
const pen = (d, w = 2.4) => `<path fill="none" stroke="${INK}" stroke-width="${w}" d="${d}"/>`;
const full = (d) => `<path fill="${INK}" d="${d}"/>`;
const dot = (x, y, r = 1.9) => `<circle fill="${INK}" cx="${x}" cy="${y}" r="${r}"/>`;
const off = (html, x = 1.8, y = 1.4) => `<g transform="translate(${x} ${y})">${html}</g>`;

const F = {
  nell:
    off(felt('#9a6847', 'M33 44C32 66 40 79 51 79S70 66 69 44C60 38 42 38 33 44ZM45 76h12v10H45Z') + felt('#5f9a92', 'M16 110C17 92 32 86 43 83L51 92 60 83C72 86 85 92 86 110Z')) +
    full('M30 58C20 52 16 40 23 33 20 22 32 12 42 14 50 6 66 8 71 17 82 19 87 33 80 41 83 48 79 56 73 58L71 45C62 39 41 39 33 45Z') +
    `<path fill="none" stroke="#e8983a" stroke-width="4.5" d="M22 50C14 4 88 4 80 50"/><rect x="15.500" y="45" width="10" height="20" rx="4" fill="#e8983a" stroke="${INK}" stroke-width="2.200"/><rect x="76.500" y="45" width="10" height="20" rx="4" fill="#e8983a" stroke="${INK}" stroke-width="2.200"/>` +
    pen('M33 50C33 67 41 79 51 79S69 67 69 50M45 77v7M57 77v7M16 110C17 92 32 86 43 83L51 92 60 83C72 86 85 92 86 110M51 92v18M27 96c-2 4-3 8-3 14M75 96c2 4 3 8 3 14') +
    pen('M39.500 55.500q4-2.600 8 0M55 55.500q4-2.600 8 0', 2.8) + dot(44, 57.500) + dot(59.500, 57.500) + pen('M51.500 60l-1.500 5h3M46 71.500q5 2.200 10 .5', 2),
  dom:
    off(felt('#e9b996', 'M32 40C31 64 38 84 50 84S69 64 68 40C60 26 40 26 32 40ZM43 80h14v10H43Z') + felt('#dfe6ea', 'M13 110C15 96 28 90 38 87L50 99 62 87C74 90 86 96 88 110Z') + felt('#c5402a', 'M46 95l5-3 5 3-1.500 6 3.500 9H43l4-9Z')) +
    full('M30 50C25 26 35 13 52 13 69 13 76 27 70 50 69 40 67 34 62 31 53 35 42 33 37 29 33 34 31 41 30 50Z') +
    pen('M31.500 46C31 66 38 84 50 84S69 66 68.500 46M31 50c-5-2-5 9 1 10M69 50c5-2 5 9-1 10M43 82v7M57 82v7M13 110C15 96 28 90 38 87L50 99 62 87C74 90 86 96 88 110M38 87l-4 7 10 6M62 87l4 7-10 6') +
    pen('M38 47.500l9-2.500M54 45l9 2.500M39 54h8M54 54h8', 2.6) + dot(43.500, 55.500) + dot(58, 55.500) + pen('M39 60q4 3 8 .500M54 60.500q4 2.500 8-.500M50.500 54l-2.500 10h5M44 73q6 2.500 13-1.500', 1.9) +
    `<g fill="${INK}" opacity=".55">${[[40, 71], [43, 76], [47, 79], [52, 80], [57, 78], [61, 73], [38, 67], [63, 68], [50, 76]].map(([x, y]) => `<circle cx="${x}" cy="${y}" r=".8"/>`).join('')}</g>`,
  tam:
    off(felt('#f0c49d', 'M32 46C32 66 40 79 51 79S70 66 70 46C60 34 42 34 32 46ZM45 76h12v10H45Z') + felt('#ff8aa6', 'M27 64 20 38 31 18 50 10 70 15 82 34 77 66 70 52 66 36 54 44 47 33 36 50 33 66Z') + felt('#8ed8c2', 'M14 110C16 94 31 87 43 84L51 92 60 84C72 87 86 94 88 110Z')) +
    pen('M27 64 20 38 31 18 50 10 70 15 82 34 77 66 70 52 66 36 54 44 47 33 36 50 33 66ZM35 25l8-6M58 17l8 6M27 40l3 8') +
    pen('M33.500 56C35 70 42 79 51 79S68 70 69.500 56M45 77v7M57 77v7M14 110C16 94 31 87 43 84L51 92 60 84C72 87 86 94 88 110') +
    pen('M43 84 49 110M60 84 54 110', 1.8) + `<circle cx="36" cy="99" r="3.500" fill="#ffd34d" stroke="${INK}" stroke-width="1.600"/><path fill="#ff5b3a" stroke="${INK}" stroke-width="1.600" d="M66 94l3 3.500-3 3.500-3-3.500Z"/><rect x="46" y="104" width="11" height="9" fill="#fff" stroke="${INK}" stroke-width="1.800"/>` +
    dot(44, 56, 2.7) + dot(59.500, 56, 2.7) + pen('M39 49q4.500-3.500 9-1M55 48q4.500-2.500 9 1', 2.2) + pen('M51.500 58.500l-1 4h2.500', 1.8) + full('M43 66.500q8.500 3 17 0-1 8.500-8.500 8.500T43 66.500Z') + felt('#ff8f7a', 'M47 73q4.500-2.500 9 0-2 1.800-4.500 1.800T47 73Z') + `<g fill="#c9794f"><circle cx="39" cy="62" r=".9"/><circle cx="42" cy="64" r=".9"/><circle cx="62" cy="64" r=".9"/><circle cx="65" cy="62" r=".9"/></g>`,
  halvard:
    off(felt('#eec3a2', 'M32 40h37v24H32Z') + felt('#ffffff', 'M29 56C24 84 37 105 50 107 63 105 77 84 72 56 66 68 58 68 50 65 42 68 35 68 29 56Z') + felt('#4d7b8c', 'M10 110C12 95 24 89 32 87L50 107 69 87C78 89 90 95 92 110Z') + felt('#4d7b8c', 'M24 42C25 20 74 18 76 39L84 45C66 41 40 41 21 46Z')) +
    pen('M24 42C25 20 74 18 76 39L84 45C66 41 40 41 21 46ZM31 45v14M70 45v14M30 47c-5-1-5 9 0 9M71 47c5-1 5 9 0 9') +
    pen('M29 56C24 84 37 105 50 107 63 105 77 84 72 56 66 68 58 68 50 65 42 68 35 68 29 56ZM40 78c2 8 5 14 7 18M60 78c-2 8-4 13-6 18M50 82v14') +
    pen('M50 65c-7-3-12 1-16 6 7 3 12 1 16-3 4 4 9 6 16 3-4-5-9-9-16-6Z', 2) + pen('M36 50q5-4 10-1M55 49q5-3 10 1', 3.6) + dot(42, 54) + dot(59.500, 54) + pen('M50.500 52l-2.500 8h5.500M34 57l3 1M67 57l-3 1', 1.8) + pen('M10 110C12 95 24 89 31 87M92 110C90 95 78 89 71 87'),
  gwen:
    off(felt('#f3cdb0', 'M32 44C32 66 40 80 50 80S69 66 69 44ZM44 77h12v10H44Z') + felt('#c9834a', 'M26 68C20 30 32 12 51 12S81 30 75 68L68 70 67 44C54 46 40 43 36 38L33 70Z') + felt('#7b6fb0', 'M15 110C17 95 31 88 43 85L50 94 58 85C70 88 84 95 86 110Z')) +
    pen('M26 68C20 30 32 12 51 12S81 30 75 68L68 70 67 44C54 46 40 43 36 38L33 70ZM34 60C36 72 42 80 50 80S66 72 67.500 60M44 78v7M57 78v7M15 110C17 95 31 88 43 85L50 94 58 85C70 88 84 95 86 110') +
    pen('M36 52h12v9H36ZM54 52h12v9H54ZM48 55h6', 2.2) + dot(42.500, 56.500) + dot(59.500, 56.500) + pen('M44 70q7 5.500 14-1M51 60l-1 4h2.500', 2) + `<circle cx="31" cy="73" r="2.400" fill="#fff" stroke="${INK}" stroke-width="1.500"/><circle cx="70.500" cy="73" r="2.400" fill="#fff" stroke="${INK}" stroke-width="1.500"/>`,
  osman:
    off(felt('#c98d62', 'M31 38C30 64 37 84 50 84S70 64 69 38C64 18 36 18 31 38ZM43 80h14v9H43Z') + felt('#e6b23c', 'M14 110C16 95 30 90 42 87L50 97 59 87C71 90 85 95 87 110Z')) +
    pen('M31 40C30 64 37 84 50 84S70 64 69 40C64 17 36 17 31 40ZM31 50c-5-2-5 9 1 10M43 82v6M57 82v6M14 110C16 95 30 90 42 87L50 97 59 87C71 90 85 95 87 110') + full('M29 52C27 40 30 32 35 27L33 47ZM71 52C73 40 70 32 65 27L67 47Z') +
    pen('M37 47l9-3M55 44l9 3', 3.2) + dot(43, 53) + dot(58.500, 53) + full('M38 69c4-6 9-6 12.500-3C54 63 59 63 63 69c-5 3-9 2.500-12.500 0C47 71.500 43 72 38 69Z') + pen('M50.500 53l-2 9h5M46 76q5 2 9 0', 1.9) + `<path fill="#3c4457" stroke="${INK}" stroke-width="2" d="M72 40l8 2-4 30-8-2Z"/>`,
  bea:
    off(felt('#a8704a', 'M33 44C33 66 40 80 50 80S68 66 68 44ZM44 77h12v10H44Z') + felt('#e0566e', 'M29 56C22 26 36 10 51 10S79 26 72 56C74 76 84 86 88 110H13C17 86 28 76 29 56Z')) + off(felt('#a8704a', 'M34 42C34 64 41 78 50 78S67 64 67 42C60 34 42 34 34 42Z')) +
    pen('M29 56C22 26 36 10 51 10S79 26 72 56C74 76 84 86 88 110H13C17 86 28 76 29 56ZM34 42C34 64 41 78 50 78S67 64 67 42C60 34 42 34 34 42ZM34 84c10 8 24 8 33 0M26 98c16 8 34 8 50 0') +
    pen('M38 50.500q4.500-3.500 8.500-.5M54 50q4-3 8.500.5', 2.2) + dot(42.500, 54) + dot(58.500, 54) + pen('M45 68q5 3.500 10 0M50.500 55l-1.500 6h3.500', 1.9) + pen('M37 57.500a6 5 0 0 0 11 0M53 57.500a6 5 0 0 0 11 0M48 57.500h5', 1.6),
  sol:
    off(felt('#e2ad83', 'M31 42C31 64 39 82 50 82S70 64 70 42ZM43 79h14v9H43Z') + felt('#ffffff', 'M28 36h45v9H28Z') + felt('#c5402a', 'M14 110C16 95 30 90 42 86H60C72 90 85 95 87 110Z')) +
    full('M31 36C30 20 40 13 51 13S72 20 70 36Z') + pen('M28 36h45v9H28ZM73 38l9-4 1 8-10 1M31.500 47C32 66 39 82 50 82S69 66 69.500 47M43 80v7M57 80v7M14 110C16 95 30 90 42 86L52 99 60 86C72 90 85 95 87 110') + pen('M38 55q4-3.500 8 0M55 55q4-3.500 8 0', 2.6) + pen('M43 68q8 6.500 16 0M51 56l-1.500 6h3', 2),
  you:
    off(felt('#d9d3c4', 'M32 42C31 64 39 81 50 81S70 64 69 42C64 22 36 22 32 42ZM12 110C14 94 30 88 42 85H59C71 88 87 94 89 110Z')) + pen('M32 42C31 64 39 81 50 81S70 64 69 42C64 22 36 22 32 42ZM44 79v7M57 79v7M12 110C14 94 30 88 42 85L51 94 59 85C71 88 87 94 89 110') + pen('M44 50c0-9 13-9 13-1 0 6-6 6-6 12M51 67v.500', 3.6),
  memo:
    off(felt('#e6a860', 'M22 50 24 18 41 32H60L77 18 79 50C84 78 68 94 50 94S17 78 22 50Z') + felt('#fff6e6', 'M38 72C38 62 63 62 63 72 63 84 57 90 50 90S38 84 38 72Z')) +
    pen('M22 50 24 18 41 32H60L77 18 79 50C84 78 68 94 50 94S17 78 22 50ZM46 34v9M50.500 33v12M55 34v9M27 62l10 2M26 70l11 0M74 62l-10 2M75 70l-11 0') + pen('M33 54q6-5 11 0M57 54q6-5 11 0', 3) + full('M46.500 66h8l-4 4.500Z') + pen('M50.500 70v4M50.500 74q-4 5-8 1M50.500 74q4 5 8 1', 2),
  bartleby:
    off(felt('#d8d3c4', 'M14 44h73v42H14Z') + felt('#fff', 'M27 14h46v32H27ZM29 72h43v30H29Z') + felt('#9fd8a0', 'M54 51h26v9H54Z')) + pen('M14 44h73v42H14ZM27 44V14h46v30M23 72h55M29 72v30h43V72M36 24h28M36 31h28M36 38h18M37 84h27M37 92h18M54 51h26v9H54Z') + pen('M58 57h4M66 57h4M74 57h2', 2.4) + dot(22, 53, 2.2),
  addie:
    off(felt('#ffffff', 'M44 56 68 8 80 54ZM40 52 24 18 52 30ZM38 61 8 30 3 44 34 78ZM82 58 98 26 88 74ZM36 82 45 62 80 59 86 77 58 102Z')) + pen('M44 56 68 8 80 54ZM40 52 24 18 52 30ZM38 61 8 30 1 40 10 39 34 78ZM82 58 98 26 88 74ZM36 82 45 62 80 59 86 77 58 102ZM68 8 62 56M45 62 58 102 80 59') + dot(11, 36.500, 1.5),
  quiet:
    off(felt('#a4714c', 'M32 46C32 66 40 80 51 80S70 66 70 46ZM45 77h12v10H45Z') + felt('#d8352a', 'M8 110C10 94 28 87 43 85L51 93 59 85C74 87 92 94 94 110Z') + felt('#d8352a', 'M27 20H75V42H27Z') + felt('#ffffff', 'M46 20C38 6 44-8 58-10 72-8 70 8 58 20Z')) +
    pen('M27 20H75V42H27ZM46 20C38 8 42-2 50-4M58 20C68 10 70 2 64-3M54 20V4M33 48C33 66 41 80 51 80S69 66 69 48M45 78v7M57 78v7M8 110C10 94 28 87 43 85L51 93 59 85C74 87 92 94 94 110M51 93v17') +
    full('M23 40H79L74 49H28Z') + `<g fill="#ffc83d" stroke="${INK}" stroke-width="1.600"><circle cx="51" cy="31" r="5.500"/><circle cx="42" cy="99" r="2.600"/><circle cx="60" cy="99" r="2.600"/><path d="M31 25h9v3.500h-9ZM62 25h9v3.500h-9ZM13 100h15v4H13ZM74 100h15v4H74Z"/></g>` +
    pen('M38 56.500q4.500-4.500 9 0M55 56.500q4.500-4.500 9 0', 2.8) + full('M40 63.500q11 3.500 22 0-1.500 13-11 13T40 63.500Z') + felt('#ffffff', 'M42.500 64.800q8.500 2 17 0l-.6 3q-8 1.800-15.800 0Z') + felt('#ff8f7a', 'M46 74q5-3.500 10 0-2 2-5 2T46 74Z'),
  regards:
    off(felt('#e4dcd0', 'M35 34C35 62 41 76 50 76S67 62 67 34Z') + felt('#8e96a3', 'M8 110C10 84 26 74 33 64L40 84 51 90 62 84 69 64C76 74 92 84 94 110Z')) + full('M18 36C32 30 70 30 84 36L70 28 67 8C58 4 43 4 35 8L32 28Z') + pen('M35 38C35 62 41 76 50.500 76S67 62 67 38M8 110C10 84 26 74 33 62L40 86 51 92 62 86 69 62C76 74 92 84 94 110M51 92v18') + pen('M39 47h9M54 47h9', 3) + dot(44, 50, 1.6) + dot(58.500, 50, 1.6) + pen('M50.500 50l-1.500 9h3M45 66.500h12', 1.8) + `<path fill="#fff" stroke="${INK}" stroke-width="2" d="M66 92l20-6 4 12-20 6Z"/>` + pen('M71 96l11-3M73 100l8-2', 1.4) + `<path fill="#fff" stroke="${INK}" stroke-width="2" d="M14 100c0-6 9-7 11-2l1 12H15Z"/>`,
  wick:
    off(felt('#7a5c9e', 'M16 110C14 60 24 12 51 8 78 12 88 60 86 110Z') + felt('#f0c49d', 'M36 48C36 66 42 76 51 76S66 66 66 48C62 40 40 40 36 48Z')) + pen('M16 110C14 60 24 12 51 8 78 12 88 60 86 110M30 66C28 46 36 30 51 28 66 30 74 46 72 66 70 78 62 84 51 84S32 78 30 66ZM51 8C58 0 66 2 68 8') + dot(45, 56, 2.5) + dot(58, 56, 2.5) + pen('M46 67q5 3.500 10 0M51.500 58l-1 4', 1.8) + pen('M40 49q4-3 8-.5M54 48.500q4-2.500 8 .5', 2) + `<path fill="#ffb648" stroke="${INK}" stroke-width="2.200" d="M74 84h14l-2 18H76Z"/>` + pen('M76 84q5-10 10 0', 2),
  hal:
    off(felt('#d9c3a8', 'M34 46h34v20H34Z') + felt('#ffffff', 'M31 60C28 86 39 104 51 108 63 104 74 86 71 60 66 70 58 70 51 67 44 70 36 70 31 60Z') + felt('#26324d', 'M32 34 36 2H66L70 34ZM6 110C8 88 22 78 31 74L51 108 71 74C80 78 94 88 96 110Z')) +
    pen('M32 34 36 2H66L70 34M12 40C28 30 74 30 90 40 74 46 28 46 12 40ZM33 45v16M69 45v16M31 60C28 86 39 104 51 108 63 104 74 86 71 60 66 70 58 70 51 67 44 70 36 70 31 60ZM6 110C8 88 22 78 30 74M96 110C94 88 80 78 72 74') + `<g stroke="${INK}" stroke-width="1.800" fill="#ffb648"><path d="M12 42h8l-1.500 9h-5ZM82 42h8l-1.500 9h-5ZM28 45h6l-1 7h-4ZM68 45h6l-1 7h-4Z"/></g>` + dot(44, 55) + dot(58.500, 55) + pen('M39 50.500q5-2 9 0M54.500 50.500q5-2 9 0', 2.6) + pen('M51 55l-2 8h4.500', 1.8),
  oona:
    off(felt('#dcae8a', 'M32 44C32 66 40 80 50 80S69 66 69 44ZM43 77h14v9H43Z') + felt('#e9e4da', 'M29 50C24 26 36 18 51 18S78 26 73 50C68 38 60 34 51 34S34 38 29 50ZM40 18C38 4 64 4 62 18Z') + felt('#7a5236', 'M14 110C16 95 30 90 42 86H60C72 90 85 95 87 110Z')) + pen('M29 50C24 26 36 18 51 18S78 26 73 50C68 38 60 34 51 34S34 38 29 50ZM40 18C38 4 64 4 62 18M32 48C32 66 40 80 50 80S69 66 69 48M43 78v7M57 78v7M14 110C16 95 30 90 42 86L51 96 60 86C72 90 85 95 87 110') + `<circle cx="59" cy="55" r="8" fill="#bfeaf5" stroke="${INK}" stroke-width="2.600"/><circle cx="59" cy="55" r="3.400" fill="${INK}"/>` + pen('M67 53l8-3', 2.4) + dot(42, 55) + pen('M37 50q5-3 9 0M44 70q6 3 12 0M50 57l-1.500 6h3M36 62l3 1M36 58l2 .5', 1.8),
  joss:
    off(felt('#b5764c', 'M27 40C26 66 36 86 50 86S75 66 74 40C68 20 33 20 27 40ZM36 80h30v12H36Z') + felt('#6b4a32', 'M4 110C8 94 24 90 36 88L51 98 66 88C78 90 94 94 98 110Z')) + full('M26 46C22 22 36 12 52 12S80 22 76 46C70 30 62 26 50 28 40 28 32 34 26 46Z') + pen('M27 44C27 68 36 86 50.500 86S74 68 74 44M36 82v8M66 82v8M4 110C8 94 24 90 36 88L51 98 66 88C78 90 94 94 98 110') + pen('M36 49l11 2M55 51l11-2', 3.4) + dot(43, 55) + dot(59, 55) + pen('M51 55l-3 9h6M42 74q9 6 18-1', 2) + `<path fill="#aab4c2" stroke="${INK}" stroke-width="2" d="M78 72h12v7H78Z"/>` + pen('M84 79v18', 3),
  quince:
    off(felt('#e8bd9a', 'M30 46C30 68 39 82 50.500 82S71 68 71 46ZM43 79h15v8H43Z') + felt('#ffffff', 'M22 46C16 18 36 6 51 6S86 18 80 46C70 34 32 34 22 46Z') + felt('#7f9a5c', 'M10 110C12 94 28 89 42 86H60C74 89 90 94 92 110Z')) + pen('M22 46C16 18 36 6 51 6S86 18 80 46C70 34 32 34 22 46ZM30 48C30 68 39 82 50.500 82S71 68 71 48M43 80v7M58 80v7M10 110C12 94 28 89 42 86L51 95 60 86C74 89 90 94 92 110') + pen('M37 55q5-4 9 0M56 55q5-4 9 0', 2.8) + pen('M41 67q10 8 20 0M51 57l-1.500 6h3', 2) + `<circle cx="37" cy="64" r="4" fill="#f0897a" opacity=".6"/><circle cx="66" cy="64" r="4" fill="#f0897a" opacity=".6"/>`,
  pym:
    off(felt('#efc6a4', 'M32 42C32 64 39 82 50 82S69 64 69 42ZM43 79h14v9H43Z') + felt('#3e5a86', 'M27 38C24 14 78 14 75 38ZM13 110C15 95 30 90 42 87H59C71 90 86 95 88 110Z')) + pen('M27 38C24 14 78 14 75 38ZM22 38h58l-4 7H27ZM32 47C32 66 39 82 50 82S69 66 69 47M43 80v7M57 80v7M13 110C15 95 30 90 42 87L51 97 59 87C71 90 86 95 88 110') + `<circle cx="51" cy="28" r="4.500" fill="#ffcf4d" stroke="${INK}" stroke-width="2"/>` + dot(43.500, 55) + dot(58.500, 55) + pen('M39 50h8M55 50h8M51 56l-1.500 6h3.500', 2) + pen('M50.500 68c-6-4-12-1-14 3M50.500 68c6-4 12-1 14 3M46 75h9', 2.6),
  vantage:
    off(felt('#f0cdb0', 'M33 42C33 64 41 80 50 80S68 64 68 42ZM44 77h12v10H44Z') + felt('#ffd34d', 'M26 40 34 14 60 6 80 22 72 46 62 30 40 34Z') + felt('#3b4bd8', 'M10 110 20 88 42 84 51 94 60 84 82 88 92 110Z')) + pen('M26 40 34 14 60 6 80 22 72 46 62 30 40 34ZM33 44C33 64 41 80 50 80S68 64 68 44M44 78v7M57 78v7M10 110 20 88 42 84 51 94 60 84 82 88 92 110') + full('M30 48H71L66 58H56L51 53 46 58H36Z') + `<path stroke="#7fe6ff" stroke-width="2" fill="none" d="M36 51h8M57 51h8"/>` + pen('M45 70l12-2', 2.4),
  tallowgate: `<path fill="${INK}" fill-rule="evenodd" d="M18 100V46C18 22 33 10 50 10S82 22 82 46V100H66V48C66 36 60 27 50 27S34 36 34 48V100Z"/><path fill="${INK}" d="M50 40c6 9 9 14 9 20a9 9 0 0 1-18 0c0-6 3-11 9-20ZM44 74h12v26H44Z"/>`,
  phone: pen('M30 6h42v98H30ZM30 18h42M30 88h42M46 96h10', 3) + pen('M38 32h20M38 42h26M38 52h14M50 66h14M44 76h20', 2.4),
};
/** The same person under another name, or somebody nobody has drawn. */
const LIKE = { wickwatcher: 'wick', avatar: 'you', hero: 'you', lamplighter: 'hal', else: 'you', cat: 'memo', printer: 'bartleby', clerk: 'pym' };

/** Real pictures, once there are any. */
const photos = new Map();
export const photo = (who, url) => (url ? photos.set(who, url) : photos.delete(who));
export const photoOf = (who) => photos.get(who) ?? null;
export const drawn = (who) => !!(F[who] ?? F[LIKE[who]]);

/** Somebody's face, as a small piece of the page. `name` is for whoever cannot see it. */
export function face(who, name = '', cls = '') {
  const url = photos.get(who);
  if (url) return `<span class="face photo ${cls}"><img src="${url}" alt="${esc(name)}" draggable="false"></span>`;
  const f = F[who] ?? F[LIKE[who]];
  if (f) return `<span class="face ${cls}" role="img" aria-label="${esc(name || who)}"><svg viewBox="0 0 100 110" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${f}</svg></span>`;
  // Nobody has drawn this one yet: the first letter will do.
  return `<span class="face none ${cls}" role="img" aria-label="${esc(name)}"><b>${esc((name || who || '?').charAt(0).toUpperCase())}</b></span>`;
}
export const FACES = Object.keys(F);

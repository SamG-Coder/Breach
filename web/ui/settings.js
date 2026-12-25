// The settings, opened from the title: the same board as in the pause, without the pause. See pause.js.
import { board } from './pause.js';

export default (ui, part) => board(ui, part ?? 'settings', true);

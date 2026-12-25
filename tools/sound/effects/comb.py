"""The tongues of the music box, one by one. The page has a cylinder of its own and turns it as slowly as the story wants."""
import numpy as np

from band import Box
from kit import dice, ends, salon, secs, studio, within

from . import ALL, Effect, fx

#: Every second key; the one between is played on its neighbour.
KEYS = list(range(57, 90, 2))
_box = Box()


def tongue(m):
    def make(d, k):
        x = _box.body(_box.whole(m, 0.72, 0))
        return ends(x[:, :secs(float(np.interp(m, [57, 72, 89], [3.4, 2.8, 1.7])))], 0, 0.5)

    make.__doc__ = f'A tongue of steel, tuned to the key {m} of a piano'
    return make


for m in KEYS:
    ALL[f'tine{m}'] = Effect(f'tine{m}', None, 1, 'the music box of `empty` and `raid3`', tongue(m))


@fx('tine0', None, 1, 'the music box: where the tongue for the high D was')
def gap(d, k):
    """The pin comes round, and there is nothing to pluck"""
    return ends(_box.body(np.concatenate([_box.gap(1.0), np.zeros((2, secs(0.05)))], axis=1)), 0, 0.02)

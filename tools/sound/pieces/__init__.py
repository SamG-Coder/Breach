"""The pieces. Each file has functions that return a finished `Piece`; the name of the function is the name of the file it becomes.

    @music('raid1', vbr=5, layers=('calm', 'engaged', 'critical'))
"""
import importlib

ALL = {}
FILES = ('waltz', 'raid', 'day', 'night')


class Music:
    def __init__(self, name, make, vbr, layers, again, use):
        self.name, self.make, self.vbr, self.layers, self.again, self.use = name, make, vbr, layers, again, use
        self.what = ' '.join((make.__doc__ or '').split())


def music(name, vbr=5, layers=None, again=1, use=''):
    """`again`: the bar at which it goes on after the last one."""

    def keep(make):
        ALL[name] = Music(name, make, vbr, layers, again, use)
        return make

    return keep


def load():
    for f in FILES:
        try:
            importlib.import_module(f'pieces.{f}')
        except ModuleNotFoundError as e:
            if e.name != f'pieces.{f}':
                raise
    return ALL

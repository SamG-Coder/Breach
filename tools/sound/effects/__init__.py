"""All effects by name. Each is a function of the dice and the number of the take; its first line says what it is.

    @fx('seal', -27, 3, 'a promise given')     the name, how loud (loudest twelfth of a second), how many takes, where it is used
"""
import importlib

ALL = {}
FILES = ('answers', 'bells', 'oaths', 'paper', 'pencil', 'office', 'street', 'hal', 'folk', 'magic', 'page', 'comb')


class Effect:
    def __init__(self, name, level, takes, use, make):
        self.name, self.level, self.takes, self.use, self.make = name, level, takes, use, make
        self.what = (make.__doc__ or '').strip().split('\n')[0]


def fx(name, level, takes=1, use=''):
    def keep(make):
        ALL[name] = Effect(name, level, takes, use, make)
        return make

    return keep


def load():
    for f in FILES:
        try:
            importlib.import_module(f'effects.{f}')
        except ModuleNotFoundError as e:
            if e.name != f'effects.{f}':
                raise
    return ALL

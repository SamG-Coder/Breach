"""The tables of docs/SOUND.md: every name, what one hears, where it is used, how it is made. Written from the programs themselves."""
import re

import beds
import effects
import make
import pieces

GROUPS = [
    ('answers', 'The answer: parry, late dodge, nod'), ('bells', 'One bell in four sizes'), ('oaths', 'Oaths, seals, stamps'), ('pencil', 'Pencil and eraser'), ('paper', 'Paper'),
    ('hal', 'The Lamplighter'), ('folk', 'Big Quiet, the crowd, the queue, the Archive'), ('magic', 'Ink, coins, Overtime, news'), ('office', 'The office and the flat'),
    ('street', 'Tram, weather, visor'), ('page', 'The page itself'), ('comb', 'The music box'),
]
MARK = re.compile(r'(<!-- (\w+) -->\n).*?(\n<!-- end -->)', re.S)


def rows(head, lines):
    return '\n'.join([f'| {" | ".join(head)} |', f'| {" | ".join("---" for _ in head)} |', *(f'| {" | ".join(str(c).replace("|", "/") for c in l)} |' for l in lines)])


def tables():
    made = effects.load()
    out = {}
    text = []
    for f, title in GROUPS:
        here = [e for e in made.values() if e.make.__module__.split('.')[-1] == f]
        if f == 'comb':
            text.append(f'### {title}\n\n`tine57` to `tine89`: every second tongue of the comb, one take each, a little out of tune as they are; `tine0`: the pin where the tongue for the high D was.')
            continue
        text.append(f'### {title}\n\n' + rows(('Name', 'What one hears', 'Used for', 'Takes', 'dB'), [(f'`{e.name}`', e.what, e.use, e.takes, f'{e.level:g}') for e in here]))
    out['new'] = '\n\n'.join(text)
    out['old'] = rows(('Name', 'What one hears', 'Now used for'), [(f'`{n}`', a, b) for n, (a, b) in make.kept().items() if n not in made])
    out['beds'] = rows(('Name', 'What one hears', 'Used for'), [(f'`{n}`', ' '.join(m.__doc__.split()), use) for n, (m, _, use, _) in beds.ALL.items()] + [
        ('`wind birds crickets water fire leaves rain`', 'recorded before', 'the Marches, as the core reports them'), ('`hall`', 'recorded before: a vast space under the earth', 'the Archive, the antechamber')])
    out['music'] = rows(('Piece', 'What it is', 'Used for', 'Layers'), [(f'`{n}`', m.what, m.use, ' '.join(m.layers) if m.layers else '') for n, m in pieces.load().items()] + [(f'`{n}`', 'from the previous game, cut to a loop', use, '') for n, use in make.OLD.items()])
    out['names'] = '`' + ' '.join(sorted(n for n in made if not n.startswith('tine'))) + '`'
    return out


def write(path):
    text = open(path).read()
    new = tables()
    open(path, 'w').write(MARK.sub(lambda m: m[1] + new[m[2]] + m[3], text))

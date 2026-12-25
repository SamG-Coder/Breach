"""Plays a piece to the eye:  python3 hear.py title  leaves made/title.wav (one file for each layer), a roll and a spectrogram."""
import os
import sys
import time

import numpy as np

import ear
import pieces
from kit import MADE, SR, secs
from score import report, roll


def render(name, write=True):
    m = pieces.load()[name]
    t = time.time()
    p = m.make()
    layers = p.mix()
    if write:
        np.save(os.path.join(MADE, f'{name}.npy'), layers.astype(np.float32))
    return m, p, layers, time.time() - t


def gallery(p, whole, path):
    """The spectrogram of the piece above those of its parts."""
    from PIL import Image, ImageDraw

    pics = [('all of it', ear.picture(whole / np.abs(whole).max() * 0.8, 740, 90))] + [(k, v[2]) for k, v in p.stems.items()]
    img = Image.new('RGB', (1500, (len(pics) + 1) // 2 * 106 + 4), (244, 237, 224))
    g = ImageDraw.Draw(img)
    for i, (n, q) in enumerate(pics):
        img.paste(Image.fromarray(q), (4 + i % 2 * 748, 4 + i // 2 * 106))
        g.text((6 + i % 2 * 748, 94 + i // 2 * 106), n, fill=(20, 21, 31))
    img.save(path)


if __name__ == '__main__':
    for name in sys.argv[1:]:
        m, p, layers, took = render(name)
        report(p, layers)
        print(f'   {took:.1f} s of work')
        roll(p, os.path.join(MADE, f'{name}-roll.png'), bars=min(p.bars, max(8, int(np.ceil(p.bars / 4)))))
        gallery(p, layers.sum(0), os.path.join(MADE, f'{name}.png'))

# The pictures of the readme: scenes.py folder-with-views folder-for-pictures
# Every view was painted twice, over black and over white. What differs is how much shows through, so that the views
# can go over any wallpaper, with the blur of glass behind them.
import sys
import numpy as np
from PIL import Image, ImageFilter

VIEWS, OUT = sys.argv[1:3]
AROUND = 26  # room for the shadow of a panel
BAR = 62


def view(name):
    b, w = (np.asarray(Image.open(f'{VIEWS}/{name}-{c}.png').convert('RGB')).astype('f4') / 255 for c in ('black', 'white'))
    if (w - b).min() < -0.15:
        sys.exit(f'{name}: the two paintings are not of the same moment, try again')
    return b, np.clip((w - b).mean(2, keepdims=True), 0, 1)


def wall(name, x, y, w, h):
    im = Image.open(f'film/art/w_{name}.png').convert('RGB')
    return [np.asarray(i).astype('f4')[y : y + h, x : x + w] / 255 for i in (im, im.filter(ImageFilter.GaussianBlur(34)))]


def put(scene, name, x, y, cut=None):
    """A view, or a piece `cut` out of it, with its corner at x, y."""
    c, soft = scene
    drawn, through = view(name)
    if cut:
        a, b, w, h = cut
        drawn, through = drawn[b : b + h, a : a + w], through[b : b + h, a : a + w]
        # The shadow fades before the cut, so that no edge is seen.
        fade = [np.clip(np.minimum(np.arange(n), np.arange(n)[::-1]) / 7, 0, 1) for n in (h, w)]
        fade = (fade[0][:, None] * fade[1][None])[..., None]
        through = np.where(through > 0.7, 1 - (1 - through) * fade, through)
    h, w = drawn.shape[:2]
    at = np.s_[y : y + h, x : x + w]
    glass = np.clip((0.70 - through) / 0.08, 0, 1)
    c[at] = drawn + through * (c[at] * (1 - glass) + soft[at] * glass)


def panel(name):
    """Where the panel stands in the picture of the whole bar."""
    t = view(name)[1][..., 0] < 0.55
    t[:BAR + 8] = False if TOP else t[:BAR + 8]
    if not TOP:
        t[-BAR - 4 :] = False
    x = np.where(t.sum(0) > 60)[0]
    y = np.where(t[:, x[0] : x[-1]].sum(1) > (x[-1] - x[0]) * 0.8)[0]
    return x[0], y[0], x[-1] - x[0] + 1, y[-1] - y[0] + 1


def save(scene, name):
    Image.fromarray((np.clip(scene[0], 0, 1) * 255 + 0.5).astype('u1')).save(f'{OUT}/{name}.jpg', quality=92, subsampling=0, optimize=True)


H = 840
TOP = True
s = wall('amber', 0, 0, 1920, H)
put(s, 'dark-music', 0, 0, (0, 0, 1920, 69))
for name, x in (('dark-quick', 105), ('dark-home', 594), ('dark-start', 1111)):
    a, b, w, h = panel(name)
    put(s, name, x - AROUND, b - 1, (a - AROUND, b - 1, w + 2 * AROUND, h + 1 + AROUND))
save(s, 'dark')

TOP = False
s = wall('light', 0, 240, 1920, H)
tall = view('light-home')[0].shape[0]
put(s, 'light-home', 0, H - BAR, (0, tall - BAR, 1920, BAR))
for name, x in (('light-weather', 101), ('light-home', 602), ('light-start', 1115)):
    a, b, w, h = panel(name)
    tall = view(name)[0].shape[0]
    put(s, name, x - AROUND, H - tall + b - AROUND, (a - AROUND, b - AROUND, w + 2 * AROUND, h + AROUND + 1))
save(s, 'light')

s = wall('dusk', 200, 150, 1500, 694)
for name, x, y in (('clips', 30, 26), ('pill-shot', 1065, 92), ('shot', 965, 228)):
    put(s, name, x, y)
save(s, 'clipboard')

def lay(scene, name, x, y):
    """One of the files of `pointers`, with its middle at x, y."""
    a = np.asarray(Image.open(f'{VIEWS}/pointers/{name}.png').convert('RGBA')).astype('f4') / 255
    h, w = a.shape[:2]
    at = np.s_[int(y - h / 2) : int(y - h / 2) + h, int(x - w / 2) : int(x - w / 2) + w]
    scene[0][at] = a[..., :3] * a[..., 3:] + scene[0][at] * (1 - a[..., 3:])


s = wall('violet', 200, 150, 1500, 740)
put(s, 'pointer', 20, 20)
for row, style in enumerate(('solid', 'glass', 'contrast', 'accent')):
    for n, shape in enumerate(('arrow', 'hand', 'text', 'nwse')):
        lay(s, f'{style}-{shape}', 1050 + n * 120, 130 + row * 160)
save(s, 'pointer')

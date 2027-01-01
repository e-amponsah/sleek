# The icon of the program: icon.py icon.ico picture.png
# Two blocks, where one is the other turned round. Each size is drawn for itself, on whole pixels, so that small ones are sharp too.
import io, struct, sys
from PIL import Image, ImageChops, ImageDraw

K = 8  # drawn so many times larger
TILE, WHITE, AMBER = ((46, 48, 55), (18, 19, 22)), (255, 255, 255), (255, 180, 67)


def block(n, x, y, w, h, big, small, over):
    """A rectangle with one round shoulder."""
    m = Image.new('L', (n * K, n * K), 0)
    d = ImageDraw.Draw(m)
    box = [v * K for v in (x, y, x + w, y + h)]
    d.rounded_rectangle((box[0], box[1], box[2] - 1, box[3] - 1), small * K, fill=255)
    a, b = (0, 0) if not over else (w - big, h - big)
    X, Y = box[0] + a * K, box[1] + b * K
    d.rectangle((X, Y, X + big * K - 1, Y + big * K - 1), fill=0)
    cx, cy = (X + big * K, Y + big * K) if not over else (X, Y)
    c = Image.new('L', m.size, 0)
    ImageDraw.Draw(c).ellipse((cx - big * K, cy - big * K, cx + big * K - 1, cy + big * K - 1), fill=255)
    q = Image.new('L', m.size, 0)
    q.paste(c.crop((int(X), int(Y), int(X + big * K), int(Y + big * K))), (int(X), int(Y)))
    return ImageChops.lighter(m, q).resize((n, n), Image.LANCZOS)


def icon(n):
    e = 0 if n <= 24 else round(n * 0.055)
    side = n - 2 * e
    m = Image.new('L', (n * K, n * K), 0)
    ImageDraw.Draw(m).rounded_rectangle((e * K, e * K, (n - e) * K - 1, (n - e) * K - 1), side * 0.25 * K, fill=255)
    inner = Image.new('L', m.size, 0)
    t = max(1.0, n / 128) * K
    ImageDraw.Draw(inner).rounded_rectangle((e * K + t, e * K + t, (n - e) * K - 1 - t, (n - e) * K - 1 - t), side * 0.25 * K - t, fill=255)
    rim = ImageChops.subtract(m, inner).resize((n, n), Image.LANCZOS)
    m = m.resize((n, n), Image.LANCZOS)
    im = Image.new('RGBA', (n, n))
    g = Image.new('RGB', (1, 256))
    for y in range(256):
        g.putpixel((0, y), tuple(round(a + (b - a) * y / 255) for a, b in zip(*TILE)))
    im.paste(g.resize((n, n)), (0, 0), m)
    # Without a rim the tile would be lost on a dark taskbar.
    im.alpha_composite(Image.merge('RGBA', [Image.new('L', (n, n), 255)] * 3 + [rim.point(lambda v: round(v * 0.20))]))
    even = lambda v: round((v - side % 2) / 2) * 2 + side % 2
    w, gap = even(side * 0.50), max(1 if side % 2 else 2, even(side * 0.055))
    if n <= 20:
        gap = 2 if side % 2 == 0 else 1
    h = round(side * 0.245)
    x, y = (n - w) / 2, (n - 2 * h - gap) / 2
    big, small = h * 0.86, max(h * 0.16, 0.5)
    for c, top, over in ((WHITE, y, False), (AMBER, y + h + gap, True)):
        l = Image.new('RGBA', (n, n), (*c, 255))
        l.putalpha(block(n, x, top, w, h, big, small, over))
        im.alpha_composite(l)
    return im


if __name__ == '__main__':
    parts = []
    for n in (16, 20, 24, 32, 40, 48, 64, 128, 256):
        b = io.BytesIO()
        icon(n).save(b, 'PNG', optimize=True)
        parts.append((n, b.getvalue()))
    at, head = 6 + 16 * len(parts), struct.pack('<3H', 0, 1, len(parts))
    for n, b in parts:
        head += struct.pack('<4B2H2I', n % 256, n % 256, 0, 0, 1, 32, len(b), at)
        at += len(b)
    open(sys.argv[1], 'wb').write(head + b''.join(b for _, b in parts))
    icon(1024).save(sys.argv[2])

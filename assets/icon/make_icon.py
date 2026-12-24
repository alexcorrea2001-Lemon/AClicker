"""Dibuja el icono de AClicker. Uso: python make_icon.py (necesita cairocffi y pillow)."""
import io
import math
from pathlib import Path

import cairocffi as cairo
from PIL import Image

HERE = Path(__file__).parent


def draw(size):
    surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, size, size)
    c = cairo.Context(surface)
    c.scale(size / 64, size / 64)
    # Fondo redondeado.
    r, a, b = 14, 1, 63
    c.new_sub_path()
    for x, y, start in [(b - r, a + r, -90), (b - r, b - r, 0), (a + r, b - r, 90), (a + r, a + r, 180)]:
        c.arc(x, y, r, math.radians(start), math.radians(start + 90))
    c.close_path()
    c.set_source_rgb(0.12, 0.54, 0.30)
    c.fill()
    c.set_source_rgb(1, 1, 1)
    # Ondas del clic alrededor de la punta.
    tip = (24, 22)
    c.set_line_width(4.5)
    c.set_line_cap(cairo.LINE_CAP_ROUND)
    for angle in (150, 195, 240, 285, 330):
        t = math.radians(angle)
        c.move_to(tip[0] + 7.5 * math.cos(t), tip[1] + 7.5 * math.sin(t))
        c.line_to(tip[0] + 14 * math.cos(t), tip[1] + 14 * math.sin(t))
        c.stroke()
    # Puntero.
    for i, (x, y) in enumerate([(24, 22), (24, 54), (32, 46.5), (37.5, 57), (43, 54), (37.8, 44), (48, 43)]):
        (c.line_to if i else c.move_to)(x, y)
    c.close_path()
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    c.set_line_width(1.5)
    c.fill_preserve()
    c.stroke()
    data = io.BytesIO()
    surface.write_to_png(data)
    return Image.open(data).convert("RGBA")


sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
images = [draw(s) for s in sizes]
images[-1].save(HERE / "aclicker.ico", sizes=[(s, s) for s in sizes], append_images=images[:-1])
images[-1].save(HERE / "aclicker-256.png")
(HERE / "window-48.rgba").write_bytes(images[sizes.index(48)].tobytes())

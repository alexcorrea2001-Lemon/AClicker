"""Crea los iconos a partir de assets/branding/logo-original.png. Necesita pillow, numpy y scipy."""
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

HERE = Path(__file__).parent
BRANDING = HERE.parent / "branding"

rgb = np.asarray(Image.open(BRANDING / "logo-original.png").convert("RGB")).astype(float)
# El fondo blanco es la zona clara unida a la esquina; el puntero, también blanco, queda dentro.
zones, _ = ndimage.label(rgb.min(axis=2) > 235)
outside = zones == zones[0, 0]
edge = ndimage.binary_dilation(outside, iterations=4) & ~outside
dark = np.array([17.0, 24.0, 33.0])
alpha = np.where(outside, 0.0, 1.0)
alpha[edge] = np.clip((255 - rgb.mean(axis=2)[edge]) / (255 - dark.mean()), 0, 1)
rgb[outside | edge] = dark
rows, cols = np.where(alpha > 0.5)
box = (cols.min(), rows.min(), cols.max() + 1, rows.max() + 1)
image = Image.fromarray(np.dstack([rgb, alpha * 255]).round().astype(np.uint8), "RGBA").crop(box)

sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
images = [image.resize((s, s), Image.LANCZOS) for s in sizes]
images[-1].save(HERE / "aclicker.ico", sizes=[(s, s) for s in sizes], append_images=images[:-1])
images[-1].save(BRANDING / "logo-256.png")
(HERE / "window-48.rgba").write_bytes(images[sizes.index(48)].tobytes())

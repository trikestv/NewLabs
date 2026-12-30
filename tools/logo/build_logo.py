#!/usr/bin/env python3
"""Fabrique le logo de l'interface et les icônes de l'application à partir de newlabs.webp.
La forme (transparence) du logo n'est jamais modifiée : seule une lueur est ajoutée sur l'étoile centrale et dans les vides autour d'elle."""
import io, os, struct, numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd
H = os.path.dirname(os.path.abspath(__file__)); R = os.path.join(H, '..', '..'); ICO = f'{R}/apps/desktop/src-tauri/icons'
src = np.array(Image.open(f'{H}/newlabs.webp').convert('RGBA')).astype(float) / 255; rgb, A = src[..., :3], src[..., 3]
lab, n = nd.label(A > .16); size = nd.sum(np.ones_like(lab), lab, range(1, n + 1)); star = nd.binary_dilation(lab == int(np.argmin(size)) + 1, iterations=2) * A  # l'étoile est la plus petite des trois formes
yy, xx = np.mgrid[:A.shape[0], :A.shape[1]]; cy, cx = nd.center_of_mass(star); d = np.hypot(yy - cy, xx - cx)
blur = lambda s: (lambda b: b / b.max())(nd.gaussian_filter(star, s)); GLOW = np.array([.55, .93, 1.0])
# 1. l'étoile s'éclaire depuis son centre ; 2. un peu de lumière se pose sur les deux branches ; 3. un halo remplit les vides
k = (.62 * np.exp(-(d / 88) ** 2) + .16) * star; lit = rgb * (1 - k[..., None]) + np.array([.93, .995, 1.0]) * k[..., None]
q = .34 * blur(46) * (1 - star); lit = 1 - (1 - lit) * (1 - GLOW * q[..., None])
h = np.clip(.62 * blur(13) + .42 * blur(40) + .16 * blur(85), 0, .92)
a = A + h * (1 - A); out = np.where(a[..., None] > 1e-4, (lit * A[..., None] + GLOW * (h * (1 - A))[..., None]) / np.maximum(a[..., None], 1e-4), 0)
logo = Image.fromarray((np.clip(np.dstack([out, a]), 0, 1) * 255 + .5).astype(np.uint8), 'RGBA').crop((110, 110, 970, 970))
logo.resize((192, 192), Image.LANCZOS).save(f'{R}/apps/web/src/logo.webp', quality=92, method=6)
def ico(img, path, sizes=(32, 16, 24, 48, 64, 128, 256)):
    """Icône Windows : images brutes, sauf la 256 px en PNG, comme le demande le format (l'explorateur ignore parfois un petit PNG). La 32 px vient en premier : c'est celle que Tauri donne à la fenêtre."""
    B = []
    for s in sizes:
        f = io.BytesIO(); img.resize((s, s), Image.LANCZOS).save(f, 'ICO', sizes=[(s, s)], bitmap_format='png' if s == 256 else 'bmp'); b = f.getvalue(); B.append((b[6:18], b[22:]))
    o = 6 + 16 * len(B); H = struct.pack('<HHH', 0, 1, len(B))
    for h, d in B: H += h + struct.pack('<I', o); o += len(d)
    open(path, 'wb').write(H + b''.join(d for _, d in B))
# Icône : même fond sombre arrondi que l'ancienne
S = 1024; bg = Image.new('RGBA', (S * 2, S * 2), (0, 0, 0, 0)); ImageDraw.Draw(bg).rounded_rectangle((0, 0, S * 2 - 1, S * 2 - 1), radius=int(S * 2 * .22), fill=(14, 15, 26, 255)); icon = bg.resize((S, S), Image.LANCZOS); w = int(S * .80); l = logo.resize((w, w), Image.LANCZOS); icon.alpha_composite(l, ((S - w) // 2, (S - w) // 2))
for name, s in (('32x32', 32), ('64x64', 64), ('128x128', 128), ('128x128@2x', 256), ('icon', 512)): icon.resize((s, s), Image.LANCZOS).save(f'{ICO}/{name}.png')
ico(icon, f'{ICO}/icon.ico'); icon.save(f'{ICO}/icon.icns'); icon.resize((32, 32), Image.LANCZOS).save(f'{R}/apps/web/public/favicon-32.png', optimize=True); icon.save(f'{R}/apps/web/public/favicon.ico', sizes=[(16, 16), (32, 32), (48, 48)])
if __name__ == '__main__':
    al = np.array(Image.open(f'{H}/newlabs.webp').convert('RGBA'))[..., 3]; print('forme intacte :', bool(np.all(a * 255 + .51 >= al)), '| pixels pleins identiques :', bool(np.array_equal(al == 255, (A == 1))))

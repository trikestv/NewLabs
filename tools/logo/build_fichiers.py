#!/usr/bin/env python3
"""Icônes des fichiers NewLabs : le logo de l'application sur une feuille au coin plié, avec une onde pour un projet (.newlabs) et des curseurs pour un preset (.nlpreset).
Chaque taille est dessinée pour elle-même : les petites perdent le détail du bas et gagnent un logo plus grand."""
import io, math, os, struct, sys, cairocffi as cairo
from PIL import Image
H = os.path.dirname(os.path.abspath(__file__)); R = os.path.join(H, '..', '..'); logo = Image.open(f'{R}/apps/web/src/logo.webp').convert('RGBA')
def feuille(s, genre):
    f = cairo.ImageSurface(cairo.FORMAT_ARGB32, s, s); c = cairo.Context(f); u = s / 256; petit = s <= 32
    w, h = (208, 248) if not petit else (224, 252); x, y, r, p = (256 - w) / 2, (256 - h) / 2, 22, 54 if not petit else 72; X, Y = x + w, y + h; c.scale(u, u)
    def tour(): c.new_path(); c.move_to(x + r, y); c.line_to(X - p, y); c.line_to(X, y + p); c.arc(X - r, Y - r, r, 0, math.pi / 2); c.arc(x + r, Y - r, r, math.pi / 2, math.pi); c.arc(x + r, y + r, r, math.pi, 1.5 * math.pi); c.close_path()
    g = cairo.LinearGradient(0, y, 0, Y); g.add_color_stop_rgb(0, .125, .13, .215); g.add_color_stop_rgb(1, .055, .059, .102); tour(); c.set_source(g); c.fill_preserve(); c.set_source_rgba(.42, .43, .62, 1); c.set_line_width(max(3, 1 / u)); c.stroke()
    # le coin plié, en violet
    c.new_path(); c.move_to(X - p, y); c.line_to(X, y + p); c.line_to(X - p + 12, y + p); c.arc(X - p + 12, y + p - 12, 12, math.pi / 2, math.pi); c.close_path(); g = cairo.LinearGradient(X - p, y + p, X, y); g.add_color_stop_rgb(0, .545, .361, .965); g.add_color_stop_rgb(1, .75, .64, 1); c.set_source(g); c.fill()
    if not petit:
        g = cairo.LinearGradient(x + 32, 0, X - 32, 0); g.add_color_stop_rgb(0, .545, .361, .965); g.add_color_stop_rgb(1, .133, .827, .933); c.set_source(g); c.set_line_cap(cairo.LINE_CAP_ROUND)
        if genre == 'projet':
            c.set_line_width(8); B = [10, 22, 38, 18, 30, 46, 26, 14, 34, 20, 10]
            for i, b in enumerate(B): q = x + 34 + i * (w - 68) / (len(B) - 1); c.move_to(q, Y - 44 - b / 2 + 4); c.line_to(q, Y - 44 + b / 2 - 4); c.stroke()
        else:
            for i, k in enumerate((.3, .68)): q = Y - 54 + i * 24; c.set_line_width(6); c.move_to(x + 36, q); c.line_to(X - 36, q); c.stroke(); c.arc(x + 36 + k * (w - 72), q, 9.5, 0, 7); c.save(); c.set_source_rgb(1, 1, 1); c.fill(); c.restore()
    f.flush(); im = Image.frombuffer('RGBA', (s, s), bytes(f.get_data()), 'raw', 'BGRa', f.get_stride(), 1).convert('RGBA')
    l = round(s * (.54 if not petit else .70)); cy = (.46 if not petit else .59); im.alpha_composite(logo.resize((l, l), Image.LANCZOS), (round((s - l) / 2), round(s * cy - l / 2))); return im
def ico(genre, path, sizes=(256, 128, 96, 64, 48, 40, 32, 24, 20, 16)):
    B = []
    for s in sizes: b = io.BytesIO(); feuille(s, genre).save(b, 'ICO', sizes=[(s, s)], bitmap_format='png' if s == 256 else 'bmp'); b = b.getvalue(); B.append((b[6:18], b[22:]))
    o = 6 + 16 * len(B); T = struct.pack('<HHH', 0, 1, len(B))
    for h, d in B: T += h + struct.pack('<I', o); o += len(d)
    open(path, 'wb').write(T + b''.join(d for _, d in B))
if __name__ == '__main__':
    for g in ('projet', 'preset'): ico(g, f'{R}/apps/desktop/src-tauri/icons/{g}.ico')
    if len(sys.argv) > 1:
        o = Image.new('RGB', (1500, 640), (32, 32, 36)); o.paste((250, 250, 250), (750, 0, 1500, 640)); app = Image.open(f'{R}/apps/desktop/src-tauri/icons/icon.png').convert('RGBA')
        for m in (0, 750):
            for j, g in enumerate((None, 'projet', 'preset')):
                q = m + 20
                for s in (256, 128, 64, 48, 32, 24, 16): i = app.resize((s, s), Image.LANCZOS) if g is None else feuille(s, g); o.paste(i, (q, 20 + j * 205 + (190 - min(190, s)) // 2 if s < 190 else 0 + j * 205), i) if s < 190 else None; q += (s + 24) if s < 190 else 0
        g = Image.new('RGB', (1060, 300), (32, 32, 36)); [g.paste(x, (20 + k * 340, 22), x) for k, x in enumerate((app.resize((256, 256), Image.LANCZOS), feuille(256, 'projet'), feuille(256, 'preset')))]; p = Image.new('RGB', (1500, 960), (60, 60, 60)); p.paste(g, (0, 0)); p.paste(o, (0, 310)); p.save(sys.argv[1])

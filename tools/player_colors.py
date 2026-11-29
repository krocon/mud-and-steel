#!/usr/bin/env python3
"""Proposal sheet of the twelve player colors (prompt 143).

Draws the colors of `godot/scenes/hud/relation_colors.gd` (PLAYER_COLORS) as
numbered marks on the ground colors of the terrain (grass, dirt track, road,
sand, mud), as the minimap shows them under the fog (darkened and greyed),
and as people with the common color vision deficiencies see them (Machado,
Oliveira and Fernandes 2009, full severity). Prints the smallest CIELAB
distances. Writes an SVG and, with ImageMagick's `magick`, a PNG:

    python3 -I tools/player_colors.py build/player_colors
"""

import itertools
import math
import shutil
import subprocess
import sys
from pathlib import Path

# Keep in step with PLAYER_COLORS in godot/scenes/hud/relation_colors.gd.
PLAYERS = ["#e6194b", "#4363d8", "#ffe119", "#f58231", "#911eb4", "#42d4f4",
           "#f032e6", "#bfef45", "#fabed4", "#00e5c0", "#ffffff", "#800000"]
NAMES = ["red", "blue", "yellow", "orange", "purple", "cyan", "magenta", "lime",
         "pink", "turquoise", "white", "maroon"]
# Ground colors of data/terrain.toml (debug colors, close to the renderer's).
GROUND = [("grass", "#5f7d3a"), ("dirt track", "#8a7350"), ("road", "#7a7a74"),
          ("sand", "#c8b47a"), ("mud", "#4e3d2a")]
CVD = {
    "protanopia": [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216],
                   [-0.003882, -0.048116, 1.051998]],
    "deuteranopia": [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413],
                     [-0.011820, 0.042940, 0.968881]],
    "tritanopia": [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602],
                   [0.004733, 0.691367, 0.303900]],
}


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def hexs(c):
    return "#%02x%02x%02x" % tuple(max(0, min(255, round(v))) for v in c)


def to_lin(c):
    c = c / 255.0
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def from_lin(c):
    c = max(0.0, min(1.0, c))
    return 255 * (c * 12.92 if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055)


def simulate(c, kind):
    lin = [to_lin(v) for v in c]
    m = CVD[kind]
    return tuple(from_lin(sum(m[r][k] * lin[k] for k in range(3))) for r in range(3))


def fogged(c):
    """The minimap under the fog: half as bright, half way to grey."""
    grey = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
    return tuple((0.5 * v + 0.5 * grey) * 0.5 for v in c)


def lab(c):
    r, g, b = (to_lin(v) for v in c)
    x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047
    y = 0.2126 * r + 0.7152 * g + 0.0722 * b
    z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883
    f = lambda t: t ** (1 / 3) if t > 0.008856 else 7.787 * t + 16 / 116
    return (116 * f(y) - 16, 500 * (f(x) - f(y)), 200 * (f(y) - f(z)))


def delta_e(a, b):
    return math.dist(lab(a), lab(b))


def luminance(c):
    return 0.2126 * to_lin(c[0]) + 0.7152 * to_lin(c[1]) + 0.0722 * to_lin(c[2])


def mark(x, y, color, number, r=15):
    text = "#111111" if luminance(color) > 0.2 else "#f6f6f2"
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="{hexs(color)}" stroke="#111" stroke-width="1.5"/>'
            f'<text x="{x}" y="{y + 5}" font-size="14" font-family="Arial" font-weight="bold" '
            f'text-anchor="middle" fill="{text}">{number}</text>')


def main():
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "build/player_colors")
    out.mkdir(parents=True, exist_ok=True)
    colors = [rgb(h) for h in PLAYERS]
    rows = [("normal vision", lambda c: c)]
    rows += [(k, lambda c, k=k: simulate(c, k)) for k in CVD]
    width, row_h, left = 1300, 62, 170
    parts = []
    y = 40
    parts.append('<text x="20" y="28" font-size="20" font-family="Arial" font-weight="bold">'
                 'Twelve player colors with numbers (prompt 143, provisional)</text>')
    for label, view in rows:
        for gname, ground in GROUND + [("fog (minimap)", None)]:
            bg = view(fogged(rgb(GROUND[0][1]))) if ground is None else view(rgb(ground))
            parts.append(f'<rect x="{left}" y="{y}" width="{width - left - 20}" height="{row_h - 8}" fill="{hexs(bg)}"/>')
            parts.append(f'<text x="20" y="{y + 22}" font-size="13" font-family="Arial">{label}</text>')
            parts.append(f'<text x="20" y="{y + 40}" font-size="12" font-family="Arial" fill="#555">on {gname}</text>')
            for k, c in enumerate(colors):
                shown = view(fogged(c) if ground is None else c)
                parts.append(mark(left + 40 + k * 92, y + (row_h - 8) // 2, shown, k + 1))
            y += row_h
        y += 14
    # Legend: names, team of the maps.
    for k, name in enumerate(NAMES):
        parts.append(f'<text x="{left + 40 + k * 92}" y="{y}" font-size="11" font-family="Arial" '
                     f'text-anchor="middle">{k + 1} {name}</text>')
        parts.append(f'<text x="{left + 40 + k * 92}" y="{y + 14}" font-size="10" font-family="Arial" '
                     f'text-anchor="middle" fill="#555">team {1 if k % 2 == 0 else 2}</text>')
    y += 30
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}">'
           f'<rect width="100%" height="100%" fill="#f4f1ea"/>{"".join(parts)}</svg>')
    (out / "player_colors.svg").write_text(svg)
    report = []
    for label, view in rows:
        seen = [view(c) for c in colors]
        pairs = sorted((delta_e(a, b), i + 1, j + 1)
                       for (i, a), (j, b) in itertools.combinations(enumerate(seen), 2))
        report.append(f"{label:14}: smallest ΔE {pairs[0][0]:5.1f} (players {pairs[0][1]} and {pairs[0][2]}), "
                      f"pairs below 10: {sum(1 for p in pairs if p[0] < 10)}")
    ground = min(delta_e(c, rgb(g)) for c in colors for _, g in GROUND)
    report.append(f"smallest ΔE of a player color to a ground color: {ground:.1f}")
    (out / "player_colors.txt").write_text("\n".join(report) + "\n")
    print("\n".join(report))
    magick = shutil.which("magick")
    if magick:
        font = Path("/System/Library/Fonts/Supplemental/Arial.ttf")
        args = ["-font", str(font)] if font.exists() else []
        subprocess.run([magick, *args, str(out / "player_colors.svg"), str(out / "player_colors.png")], check=True)
        print(f"wrote {out / 'player_colors.png'}")


if __name__ == "__main__":
    main()

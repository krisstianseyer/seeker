"""Renders the Seeker app icon: a radar sweep on a deep-teal tile."""

from __future__ import annotations

import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw

TEAL = (15, 118, 110)
TEAL_DARK = (11, 88, 82)
WHITE = (255, 255, 255)
SUPERSAMPLE = 4


def draw_icon(size: int) -> Image.Image:
    s = size * SUPERSAMPLE
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    radius = s * 0.22
    draw.rounded_rectangle((0, 0, s - 1, s - 1), radius=radius, fill=TEAL + (255,))
    # Soft top-left highlight for a subtle tile depth.
    draw.rounded_rectangle(
        (s * 0.04, s * 0.04, s - s * 0.04, s - s * 0.04),
        radius=radius * 0.9,
        outline=TEAL_DARK + (255,),
        width=max(1, int(s * 0.008)),
    )

    cx, cy = s / 2, s / 2
    outer = s * 0.335
    rings = (0.42, 0.72, 1.0)
    for factor in rings:
        r = outer * factor
        draw.ellipse(
            (cx - r, cy - r, cx + r, cy + r),
            outline=WHITE + (70,),
            width=max(1, int(s * 0.011)),
        )

    # Sweep wedge with a fading tail built from narrow pie slices.
    start = -62.0
    end = 0.0
    steps = 46
    for index in range(steps):
        a0 = start + (end - start) * index / steps
        a1 = start + (end - start) * (index + 1) / steps + 0.4
        alpha = int(8 + 78 * (index / steps) ** 2)
        draw.pieslice(
            (cx - outer, cy - outer, cx + outer, cy + outer),
            start=a0,
            end=a1,
            fill=WHITE + (alpha,),
        )

    # Bright sweep edge.
    edge = math.radians(end)
    draw.line(
        (cx, cy, cx + outer * math.cos(edge), cy + outer * math.sin(edge)),
        fill=WHITE + (240,),
        width=max(2, int(s * 0.024)),
    )

    # Blips.
    for angle_deg, dist, dot in ((-38, 0.58, 0.055), (12, 0.8, 0.042), (-14, 0.93, 0.03)):
        ang = math.radians(angle_deg)
        px = cx + outer * dist * math.cos(ang)
        py = cy + outer * dist * math.sin(ang)
        r = s * dot
        draw.ellipse((px - r, py - r, px + r, py + r), fill=WHITE + (235,))

    r = s * 0.036
    draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=WHITE + (255,))

    return img.resize((size, size), Image.LANCZOS)


def main() -> None:
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("assets/icon-source.png")
    target.parent.mkdir(parents=True, exist_ok=True)
    draw_icon(1024).save(target)
    favicon = Path("public/favicon.png")
    favicon.parent.mkdir(parents=True, exist_ok=True)
    draw_icon(64).save(favicon)
    print(f"wrote {target} and {favicon}")


if __name__ == "__main__":
    main()

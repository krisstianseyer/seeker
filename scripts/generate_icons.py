"""Renders the Seeker app icon: a bold radar sweep on a deep-teal tile.

The mark is kept deliberately chunky so it stays readable at 16 px in the
Windows notification area and at 24 px on the taskbar.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw

TEAL = (15, 118, 110)
WHITE = (255, 255, 255)
SUPERSAMPLE = 4


def draw_icon(size: int) -> Image.Image:
    s = size * SUPERSAMPLE
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    radius = s * 0.235
    draw.rounded_rectangle((0, 0, s - 1, s - 1), radius=radius, fill=TEAL + (255,))

    cx = cy = s / 2
    outer = s * 0.345
    center_dot = s * 0.05

    # Sweep: a translucent wedge blended on its own layer, then the needle line.
    sweep = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    sweep_draw = ImageDraw.Draw(sweep)
    for index in range(28):
        a0 = -96 + 51 * index / 28
        a1 = -96 + 51 * (index + 1) / 28 + 0.7
        alpha = int(12 + 92 * (index / 28) ** 2)
        sweep_draw.pieslice(
            (cx - outer, cy - outer, cx + outer, cy + outer),
            start=a0,
            end=a1,
            fill=WHITE + (alpha,),
        )
    img = Image.alpha_composite(img, sweep)
    draw = ImageDraw.Draw(img)

    # Rings, drawn over the sweep so they stay visible.
    for factor, alpha, width in ((1.0, 220, 0.030), (0.70, 150, 0.024), (0.40, 110, 0.022)):
        r = outer * factor
        draw.ellipse(
            (cx - r, cy - r, cx + r, cy + r),
            outline=WHITE + (alpha,),
            width=max(2, int(s * width)),
        )
    # Leading edge of the sweep.
    draw.line(
        (cx, cy, cx + outer * math.cos(math.radians(-45)), cy + outer * math.sin(math.radians(-45))),
        fill=WHITE + (255,),
        width=max(3, int(s * 0.034)),
    )

    # Blips.
    for angle_deg, dist, dot in ((26, 0.54, 0.046), (148, 0.80, 0.032)):
        ang = math.radians(angle_deg)
        px = cx + outer * dist * math.cos(ang)
        py = cy + outer * dist * math.sin(ang)
        r = s * dot
        draw.ellipse((px - r, py - r, px + r, py + r), fill=WHITE + (245,))

    # Center marker.
    draw.ellipse(
        (cx - center_dot, cy - center_dot, cx + center_dot, cy + center_dot),
        fill=WHITE + (255,),
    )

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

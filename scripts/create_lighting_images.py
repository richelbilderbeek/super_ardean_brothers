#!/usr/bin/env python3
"""Create the pictures that show how the lighting of the game works,
for the 'Lighting' section of the requirements.

Each picture shows a side view of the 2D world: the sun, its rays,
the ground, and what is in the light (bright) or in shadow (dark).

Usage, from the root of the repository:

    python3 scripts/create_lighting_images.py
"""

import math
import os

FOLDER = "docs/images/lighting"
WIDTH = 320
HEIGHT = 160
GROUND = 120
BRIGHT = "#ffffff"
DARK = "#737373"
SUN = "#fff099"
PLAYER = "#ff4040"


def svg(body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" '
        f'viewBox="0 0 {WIDTH} {HEIGHT}">\n'
        f'<rect width="{WIDTH}" height="{HEIGHT}" fill="#000000"/>\n{body}</svg>\n'
    )


def sun_and_rays(angle, count=5):
    """The sun in the upper right, at an angle above the horizon, with parallel rays"""
    dx, dy = math.cos(math.radians(angle)), -math.sin(math.radians(angle))
    sun = (WIDTH - 30, 24)
    parts = [f'<circle cx="{sun[0]}" cy="{sun[1]}" r="12" fill="{SUN}"/>']
    for index in range(count):
        x = 40 + index * 55
        start = (x + 70 * dx, GROUND - 4 + 70 * dy)
        parts.append(
            f'<line x1="{start[0]:.1f}" y1="{start[1]:.1f}" x2="{x}" y2="{GROUND - 4}" '
            f'stroke="{SUN}" stroke-width="1" stroke-dasharray="3 3"/>'
        )
    return "\n".join(parts) + "\n"


def ground(shadow_from, shadow_to):
    """The ground: bright in the light, dark in the shadow, never dashed"""
    parts = []
    if shadow_from > 0:
        parts.append(f'<line x1="0" y1="{GROUND}" x2="{shadow_from}" y2="{GROUND}" stroke="{BRIGHT}" stroke-width="3"/>')
    parts.append(f'<line x1="{shadow_from}" y1="{GROUND}" x2="{shadow_to}" y2="{GROUND}" stroke="{DARK}" stroke-width="3"/>')
    if shadow_to < WIDTH:
        parts.append(f'<line x1="{shadow_to}" y1="{GROUND}" x2="{WIDTH}" y2="{GROUND}" stroke="{BRIGHT}" stroke-width="3"/>')
    return "\n".join(parts) + "\n"


def player(x, height=40):
    """A player: a standing outline, its feet on the ground"""
    top = GROUND - 2 - height
    return (
        f'<rect x="{x - 8}" y="{top}" width="16" height="{height}" fill="none" '
        f'stroke="{PLAYER}" stroke-width="2"/>\n'
    )


def label(x, y, text):
    return f'<text x="{x}" y="{y}" fill="#ffffff" font-family="sans-serif" font-size="11">{text}</text>\n'


def shadow_picture():
    """A player casts a shadow on the ground, away from the sun"""
    angle = 42
    x = 200
    length = 40 / math.tan(math.radians(angle))
    body = sun_and_rays(angle) + ground(x - 8 - length, x - 8) + player(x)
    body += label(10, 145, "bright") + label(x - 8 - length, 145, "shadow") + label(250, 145, "bright")
    return svg(body)


def sprite_picture():
    """A block casts a shadow on part of a sprite: that part is darker"""
    angle = 42
    block_x, block_y = 220, 40
    body = sun_and_rays(angle)
    body += f'<rect x="{block_x}" y="{block_y}" width="32" height="16" fill="none" stroke="{BRIGHT}" stroke-width="2"/>\n'
    # The shadow of the block reaches down to the left
    drop = GROUND - (block_y + 16)
    left = block_x - drop / math.tan(math.radians(angle))
    body += ground(left, left + 32)
    # A plant: its lower part in shadow is darker
    plant_x = left + 16
    body += (
        f'<line x1="{plant_x}" y1="{GROUND - 2}" x2="{plant_x}" y2="{GROUND - 22}" stroke="#802030" stroke-width="3"/>\n'
        f'<line x1="{plant_x}" y1="{GROUND - 22}" x2="{plant_x}" y2="{GROUND - 44}" stroke="#ff4060" stroke-width="3"/>\n'
    )
    body += label(plant_x + 8, GROUND - 30, "in the light") + label(plant_x + 8, GROUND - 8, "in shadow")
    return svg(body)


def main():
    os.makedirs(FOLDER, exist_ok=True)
    for name, picture in [("shadow_on_the_ground", shadow_picture()), ("sprite_in_shadow", sprite_picture())]:
        with open(f"{FOLDER}/{name}.svg", "w") as file:
            file.write(picture)


if __name__ == "__main__":
    main()

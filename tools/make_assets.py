#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real UI: dark premium dashboard, cyan/violet circular iris,
big 20-20-20 numbers, glass cards and pills. The animation counts the
20-second look-away down while the pupil gently dilates.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
CYAN = (34, 211, 238)
VIOLET = (167, 139, 250)
DEEP = (7, 7, 20)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def iris(d, cx, cy, r, t):
    """Concentric cyan/violet iris with countdown arc and dilating pupil."""
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(255, 255, 255, 14),
              outline=(165, 243, 252, 130), width=3)
    steps = 26
    for i in range(steps, 0, -1):
        frac = i / steps
        rr = r * 0.82 * frac
        col = lerp((11, 11, 30), CYAN, frac ** 1.6)
        if 0.45 < frac < 0.85:
            col = lerp(col, (124, 58, 237), 0.55)
        d.ellipse([cx - rr, cy - rr, cx + rr, cy + rr], fill=col + (255,))
    # fine radial fibres
    for k in range(48):
        ang = k * math.tau / 48
        r0, r1 = r * 0.34, r * 0.78
        d.line([(cx + r0 * math.cos(ang), cy + r0 * math.sin(ang)),
                (cx + r1 * math.cos(ang), cy + r1 * math.sin(ang))],
               fill=(165, 243, 252, 60), width=2)
    pupil = r * (0.27 + 0.09 * t)
    d.ellipse([cx - pupil, cy - pupil, cx + pupil, cy + pupil],
              fill=(5, 5, 15, 255), outline=VIOLET + (255,), width=4)
    d.ellipse([cx - r * 0.34, cy - r * 0.42, cx - r * 0.16, cy - r * 0.24],
              fill=(255, 255, 255, 235))
    d.ellipse([cx + r * 0.2, cy + r * 0.24, cx + r * 0.3, cy + r * 0.34],
              fill=(165, 243, 252, 200))
    # countdown arc (20s look-away progress)
    box = [cx - r * 0.93, cy - r * 0.93, cx + r * 0.93, cy + r * 0.93]
    d.arc(box, start=-90, end=-90 + 360 * t, fill=CYAN + (255,), width=10)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), DEEP)
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=lerp((7, 10, 26), (16, 8, 34), y / H))
    d.ellipse([-220, -260, 380, 300], fill=CYAN + (46,))
    d.ellipse([830, 430, 1400, 940], fill=(124, 58, 237, 52))
    # top pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18),
                        outline=(165, 243, 252, 70))
    d.text((72, 50), "ARA 1135 · Vision Companion", font=font(26, True),
           fill=(236, 254, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28,
                            fill=CYAN + (255,) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(11, 11, 30) if i == 0 else (207, 250, 254))
    d.text((52, 116), "The 20 · 20 · 20 rule", font=font(32, True),
           fill=(236, 254, 255))
    # hero glass panel with iris + countdown
    d.rounded_rectangle([48, 172, 560, 702], 32, fill=(255, 255, 255, 15),
                        outline=(165, 243, 252, 60), width=2)
    iris(d, 304, 380, 168, t)
    left = 20.0 * (1 - t)
    d.text((304, 584), f"{left:.1f}s", font=font(54, True),
           fill=(255, 255, 255), anchor="ma")
    d.text((304, 652), "look far away · blink gently", font=font(21),
           fill=(199, 210, 254), anchor="ma")
    # three big 20s
    labels = ["20", "20", "20"]
    subs = ["minutes screen", "seconds away", "feet (6 m)"]
    for i in range(3):
        x = 592 + i * 188
        d.rounded_rectangle([x, 172, x + 172, 330], 26,
                            fill=(255, 255, 255, 15), outline=VIOLET + (150,), width=2)
        d.text((x + 86, 196), labels[i], font=font(76, True),
               fill=lerp(CYAN, VIOLET, i / 2), anchor="ma")
        d.text((x + 86, 292), subs[i], font=font(18),
               fill=(199, 210, 254), anchor="ma")
    # score + stats cards (real demo numbers)
    cards = [("ROUTINE SCORE", "47.5 / 100"), ("ADHERENCE", "56.0%"),
             ("BREAKS", "14 / 25")]
    for i, (lab, val) in enumerate(cards):
        y = 356 + i * 118
        d.rounded_rectangle([592, y, 1152, y + 100], 26,
                            fill=(255, 255, 255, 16), outline=(255, 255, 255, 45))
        d.text((622, y + 16), lab, font=font(18, True), fill=CYAN)
        d.text((622, y + 42), val, font=font(38, True), fill=(255, 255, 255))
        if i == 0:
            d.rounded_rectangle([880, y + 58, 1120, y + 78], 10,
                                fill=(255, 255, 255, 35))
            d.rounded_rectangle([880, y + 58, 880 + 240 * 0.475, y + 78], 10,
                                fill=VIOLET)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 15) for i in range(16)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=130, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()

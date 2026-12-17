#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real UI: dark premium dashboard, yellow neon, side rail with
the channel checklist, a big score ring and the ranked bottleneck list.
Demo data matches the Rust core (overall 51.77, weak).
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
YELLOW = (250, 204, 21)
AMBER = (245, 158, 11)
CREAM = (254, 249, 195)
MUTED = (231, 201, 138)

# (label, score) in bottleneck-ranking order, same as the demo diagnosis.
CHANNELS = [
    ("Photos", 28), ("Google profile", 42), ("Reviews", 35),
    ("Local SEO", 31), ("Opening hours", 85), ("Offers", 47),
    ("WhatsApp", 78), ("Social media", 64), ("Website", 58),
    ("Signage", 70),
]
BOTTLENECKS = [
    ("1  Photos", 252.0), ("2  Google profile", 174.0),
    ("3  Reviews", 130.0), ("4  Local SEO", 124.2),
    ("5  Opening hours", 90.0),
]
OVERALL = 51.77


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = "/usr/share/fonts/truetype/dejavu/" + name
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def frame(t=0.35):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (23, 18, 4))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(23 + int(14 * y / H), 18 + int(10 * y / H), 4))
    d.ellipse([-200, -240, 380, 300], fill=YELLOW + (30,))
    d.ellipse([860, 440, 1400, 920], fill=AMBER + (26,))

    # Header pills + language selector.
    d.rounded_rectangle([48, 32, 648, 88], 28, fill=(255, 255, 255, 18),
                        outline=YELLOW + (110,))
    d.text((72, 46), "ARA 1291 · Local Marketing Consultant",
           font=font(23, True), fill=CREAM)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 32, x + 60, 88], 28,
                            fill=YELLOW if i == 0 else (255, 255, 255, 20))
        d.text((x + 15, 48), lab, font=font(20, True),
               fill=(66, 32, 6) if i == 0 else CREAM)
    d.text((52, 104), "Local-presence diagnosis · Horizonte Bakery & Cafe",
           font=font(27, True), fill=(255, 255, 255))

    # Left rail: channel checklist.
    d.rounded_rectangle([48, 152, 348, 706], 30, fill=(255, 255, 255, 16),
                        outline=YELLOW + (90,), width=2)
    d.text((74, 172), "Channel checklist", font=font(23, True), fill=CREAM)
    for i, (label, score) in enumerate(CHANNELS):
        y = 214 + i * 48
        d.rounded_rectangle([70, y, 326, y + 40], 13, fill=(255, 255, 255, 14))
        if score >= 70:
            d.rounded_rectangle([82, y + 7, 108, y + 33], 8, fill=YELLOW)
            mark, mc = "✓", (66, 32, 6)
        elif score >= 45:
            d.rounded_rectangle([82, y + 7, 108, y + 33], 8, outline=YELLOW, width=3)
            mark, mc = "!", YELLOW
        else:
            d.rounded_rectangle([82, y + 7, 108, y + 33], 8,
                                outline=(239, 68, 68), width=3)
            mark, mc = "×", (252, 165, 165)
        d.text((88, y + 8), mark, font=font(20, True), fill=mc)
        d.text((120, y + 9), label, font=font(19), fill=CREAM)
        d.text((288, y + 9), str(score), font=font(19, True), fill=MUTED)

    # Center: big score ring (conic-gradient in the real UI).
    d.rounded_rectangle([372, 152, 664, 706], 30, fill=(255, 255, 255, 16),
                        outline=YELLOW + (90,), width=2)
    cx, cy, r = 518, 368, 128
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(255, 255, 255, 40), width=30)
    sweep = 360.0 * (OVERALL / 100.0) * (0.55 + 0.45 * t)
    d.arc([cx - r, cy - r, cx + r, cy + r], start=-90, end=-90 + sweep,
          fill=YELLOW, width=30)
    ang = math.radians(-90 + sweep)
    ex, ey = cx + r * math.cos(ang), cy + r * math.sin(ang)
    d.ellipse([ex - 17, ey - 17, ex + 17, ey + 17], fill=(253, 224, 71))
    d.text((cx, cy - 58), "PRESENCE", font=font(19, True), fill=MUTED, anchor="ma")
    d.text((cx, cy - 26), f"{OVERALL:.2f}", font=font(62, True),
           fill=(253, 224, 71), anchor="ma")
    d.text((cx, cy + 48), "/ 100 · weak", font=font(21, True), fill=MUTED, anchor="ma")
    d.rounded_rectangle([458, 538, 578, 584], 23, fill=YELLOW)
    d.text((518, 549), "WEAK", font=font(22, True), fill=(66, 32, 6), anchor="ma")
    d.text((518, 600), "Quick wins:", font=font(18, True),
           fill=MUTED, anchor="ma")
    d.text((518, 628), "photos · google · hours", font=font(18),
           fill=MUTED, anchor="ma")
    d.text((518, 656), "offers · whatsapp · social", font=font(18),
           fill=MUTED, anchor="ma")

    # Right: ranked bottlenecks with priority bars.
    d.rounded_rectangle([688, 152, 1152, 706], 30, fill=(255, 255, 255, 16),
                        outline=YELLOW + (90,), width=2)
    d.text((716, 172), "Bottlenecks, ranked", font=font(23, True), fill=CREAM)
    d.text((716, 204), "priority = gap × impact ÷ effort", font=font(18), fill=MUTED)
    for i, (label, prio) in enumerate(BOTTLENECKS):
        y = 248 + i * 90
        d.rounded_rectangle([716, y, 1124, y + 76], 18, fill=(255, 255, 255, 14))
        d.text((736, y + 12), label, font=font(21, True), fill=CREAM)
        d.text((1104, y + 12), f"{prio:.2f}", font=font(21, True),
               fill=(253, 224, 71), anchor="ra")
        d.rounded_rectangle([736, y + 48, 1104, y + 62], 7, fill=(255, 255, 255, 35))
        w = 368 * (prio / 252.0) * (0.6 + 0.4 * t)
        d.rounded_rectangle([736, y + 48, 736 + w, y + 62], 7, fill=YELLOW)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import io, os, struct, sys
import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
FONTS = "/usr/share/fonts/truetype/noto"
ART = os.path.join(HERE, "..", "ui", "art")
INK = (42, 38, 34, 255)
PAPER = (251, 248, 240, 255)
STRIP = (238, 229, 209, 255)
RULE = (205, 195, 174, 255)
RED = (198, 40, 40, 255)
DAYS = ["#2f6690", "#3a7d44", "#6b4c9a", "#b0651d", "#1f7a7a", "#8c5a2b", "#b3261e"]
DISC = (246, 246, 240, 255)
DISC_RIM = (176, 176, 168, 255)
DISC_RING = (196, 198, 194, 255)
CAR = (126, 176, 214, 255)
SIZES = [16, 24, 32, 48, 64, 128, 256]
PNG_ONLY = [512]
DESIGNS = ["sheet", "week", "grid", "disc", "app", "seven"]


def hexc(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5)) + (255,)


_pics = {}


def pic(name):
    if name not in _pics:
        p = os.path.join(ART, "ultimate.png" if name == "disc" else "cars/55-gordini.png")
        im = Image.open(p).convert("RGBA")
        _pics[name] = im.crop(im.getchannel("A").point(lambda v: 255 if v > 8 else 0).getbbox())
    return _pics[name]


def paste_pic(im, p, box):
    if isinstance(p, str):
        p = pic(p)
    w, h = box[2] - box[0], box[3] - box[1]
    k = min(w / p.width, h / p.height)
    q = p.resize((max(1, round(p.width * k)), max(1, round(p.height * k))), Image.LANCZOS)
    im.alpha_composite(q, (round(box[0] + (w - q.width) / 2), round(box[1] + (h - q.height) / 2)))


def disc_vec(d, cx, cy, ax, ay, depth, ow, rings=True):
    d.ellipse((cx - ax - ow, cy - ay - ow, cx + ax + ow, cy + ay + ow), fill=INK)
    d.ellipse((cx - ax - ow, cy - ay + depth - ow, cx + ax + ow, cy + ay + depth + ow), fill=INK)
    d.rectangle((cx - ax - ow, cy, cx + ax + ow, cy + depth), fill=INK)
    d.ellipse((cx - ax, cy - ay + depth, cx + ax, cy + ay + depth), fill=DISC_RIM)
    d.rectangle((cx - ax, cy, cx + ax, cy + depth), fill=DISC_RIM)
    d.ellipse((cx - ax, cy - ay, cx + ax, cy + ay), fill=DISC)
    if rings:
        k = 0.72
        d.ellipse((cx - ax * k, cy - ay * k, cx + ax * k, cy + ay * k), outline=DISC_RING, width=max(1, round(ow * 0.8)))


def car_vec(d, x0, y0, w, colour=CAR):
    s = w / 28.0
    poly = [(0.5, 3.4), (2, 1.6), (6, 0.6), (12, 0.4), (14, -0.6), (17.5, -0.8), (20, 0.4), (26, 1.2), (27.8, 2.4), (27.8, 4.2), (1, 4.4)]
    d.polygon([(x0 + x * s, y0 + (y + 1.2) * s) for x, y in poly], fill=colour, outline=INK, width=max(1, round(0.35 * s)))
    for wx in (5.5, 22.5):
        r = 3.1 * s
        cy = y0 + 5.4 * s
        d.ellipse((x0 + wx * s - r, cy - r, x0 + wx * s + r, cy + r), fill=INK)
        d.ellipse((x0 + wx * s - r * 0.42, cy - r * 0.42, x0 + wx * s + r * 0.42, cy + r * 0.42), fill=(170, 170, 170, 255))


def page(d, u, n, x0, y0, x1, y1, lw, shadow=True):
    r = 2.6 * u
    if n >= 48 and shadow:
        d.rounded_rectangle((x0 + 0.6 * u, y0 + 0.9 * u, x1 + 0.6 * u, y1 + 0.9 * u), r, fill=(0, 0, 0, 60))
    d.rounded_rectangle((x0, y0, x1, y1), r, fill=PAPER, outline=INK, width=lw)


def rings(d, u, x0, x1, y0, k):
    for i in range(k):
        cx = x0 + (x1 - x0) * (i + 1) / (k + 1)
        rw = 1.1 * u
        d.rounded_rectangle((cx - rw / 2, y0 - 2.6 * u, cx + rw / 2, y0 + 1.6 * u), rw / 2, fill=(110, 104, 96, 255), outline=INK,
                            width=max(1, round(0.3 * u)))


def week_row(d, x0, x1, y0, y1):
    w = (x1 - x0) / 7
    for i, c in enumerate(DAYS):
        d.rectangle((round(x0 + i * w), round(y0), round(x0 + (i + 1) * w), round(y1)), fill=hexc(c))


def lwidth(n, u, S):
    return max(S, round((1.6 if n <= 24 else 1.1) * u)) if n < 64 else round(0.75 * u)


def heading(d, x0, y0, x1, hy, u, colour):
    d.rounded_rectangle((x0, y0, x1, hy), 2.6 * u, fill=colour)
    d.rectangle((x0, y0 + 2.6 * u, x1, hy), fill=colour)


def d_sheet(im, d, n, u, S):
    small = n <= 24
    lw = lwidth(n, u, S)
    x0, y0, x1, y1 = (1.0 * u, 3.0 * u, 31.0 * u, 31.0 * u) if small else (1.5 * u, 4.5 * u, 30.5 * u, 30.5 * u)
    page(d, u, n, x0, y0, x1, y1, lw)
    ry0 = y0 + (2.6 if n >= 48 else 0.0) * u
    ry1 = ry0 + (7.0 if small else 6.0) * u
    week_row(d, x0 + lw * 0.5, x1 - lw * 0.5, ry0 + (lw * 0.5 if n < 48 else 0), ry1)
    if n < 48:
        d.rounded_rectangle((x0, y0, x1, y1), 2.6 * u, outline=INK, width=lw)
    else:
        d.rectangle((x0 + lw * 0.5, y0 + lw * 0.5, x1 - lw * 0.5, ry0), fill=STRIP)
        d.line((x0 + lw * 0.5, ry1, x1 - lw * 0.5, ry1), fill=INK, width=max(S, round(0.35 * u)))
        rings(d, u, x0, x1, y0, 4 if n >= 64 else 3)
    body_top = ry1 + (1.6 if small else 2.0) * u
    if n >= 48:
        paste_pic(im, "disc", (2.6 * u, body_top + 0.2 * u, 19.0 * u, y1 - 6.4 * u))
        paste_pic(im, "car", (14.0 * u, y1 - 9.0 * u, 29.6 * u, y1 - 1.0 * u))
    else:
        cy, ax, ay = (body_top + y1) / 2 - 0.4 * u, 12.0 * u, (7.0 if small else 6.6) * u
        disc_vec(d, 16.0 * u, cy, ax, ay, (2.4 if small else 2.0) * u, max(S, round((1.3 if small else 0.7) * u)), rings=n >= 24)


def d_week(im, d, n, u, S):
    lw = lwidth(n, u, S)
    x0, y0, x1, y1 = 0.8 * u, 3.0 * u, 31.2 * u, 30.0 * u
    page(d, u, n, x0, y0, x1, y1, lw)
    hy = y0 + (7.0 if n <= 32 else 5.0) * u
    week_row(d, x0 + lw * 0.5, x1 - lw * 0.5, y0 + lw * 0.5, hy)
    w = (x1 - x0) / 7
    if n >= 32:
        for i in range(1, 7):
            d.line((x0 + i * w, hy, x0 + i * w, y1 - lw * 0.5), fill=RULE if n >= 48 else (180, 170, 150, 255), width=max(S, round(0.3 * u)))
    if n >= 48:
        rings(d, u, x0, x1, y0, 3)
        paste_pic(im, "disc", (x0 + 1 * w + 0.2 * u, hy + 5 * u, x0 + 2 * w - 0.2 * u, hy + 13 * u))
        paste_pic(im, pic("car").rotate(90, expand=True), (x0 + 5 * w + 0.3 * u, hy + 2.0 * u, x0 + 6 * w - 0.3 * u, y1 - 2.0 * u))
        for i in (0, 2, 3, 4, 6):
            cx, cy = x0 + (i + 0.5) * w, hy + 9 * u
            d.ellipse((cx - 0.9 * u, cy - 0.9 * u, cx + 0.9 * u, cy + 0.9 * u), fill=INK)
    else:
        disc_vec(d, x0 + 1.5 * w, (hy + y1) / 2, w * 0.42, w * 0.30, 1.0 * u, max(S, round(0.6 * u)), rings=False)
        d.rectangle((x0 + 5 * w + 0.6 * u, hy + 3 * u, x0 + 6 * w - 0.6 * u, y1 - 3 * u), fill=CAR, outline=INK, width=max(S, round(0.5 * u)))
        d.rounded_rectangle((x0, y0, x1, y1), 2.6 * u, outline=INK, width=lw)


def d_grid(im, d, n, u, S):
    m = 0.8 * u
    cols = 4
    gw, gh = (32 * u - 2 * m) / cols, (32 * u - 2 * m - 3 * u) / 2
    y_top = 3 * u + m
    for k in range(8):
        cx0 = m + (k % cols) * gw
        cy0 = y_top + (k // cols) * gh
        g = 0.5 * u
        box = (cx0 + g, cy0 + g, cx0 + gw - g, cy0 + gh - g)
        d.rounded_rectangle(box, 1.2 * u, fill=PAPER, outline=INK, width=max(S, round((1.0 if n <= 24 else 0.5) * u)))
        if k < 7:
            hb = (box[0], box[1], box[2], box[1] + (3.2 if n <= 32 else 2.4) * u)
            d.rounded_rectangle(hb, 1.2 * u, fill=hexc(DAYS[k]))
            d.rectangle((hb[0], hb[1] + 1.2 * u, hb[2], hb[3]), fill=hexc(DAYS[k]))
            inner = (box[0] + 0.5 * u, hb[3] + 0.4 * u, box[2] - 0.5 * u, box[3] - 0.4 * u)
            if k == 1:
                if n >= 48:
                    paste_pic(im, "disc", inner)
                else:
                    cxx, cyy = (inner[0] + inner[2]) / 2, (inner[1] + inner[3]) / 2 - 0.4 * u
                    disc_vec(d, cxx, cyy, (inner[2] - inner[0]) * 0.42, (inner[3] - inner[1]) * 0.26, 0.9 * u, max(S, round(0.5 * u)), rings=False)
            elif k == 5:
                if n >= 48:
                    paste_pic(im, "car", inner)
                else:
                    car_vec(d, inner[0], (inner[1] + inner[3]) / 2 - 3.6 * (inner[2] - inner[0]) / 28, inner[2] - inner[0])
        else:
            cxx, cyy, r = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2, min(box[2] - box[0], box[3] - box[1]) * 0.32
            d.ellipse((cxx - r, cyy - r, cxx + r, cyy + r), outline=RED, width=max(S, round((1.4 if n <= 24 else 0.8) * u)))
    d.rounded_rectangle((m + 0.5 * u, 0.6 * u, 32 * u - m - 0.5 * u, 2.6 * u), 1.0 * u, fill=STRIP, outline=INK, width=max(S, round(0.5 * u)))


def d_disc(im, d, n, u, S):
    small = n <= 24
    lw = lwidth(n, u, S)
    x0, y0, x1, y1 = (1.0 * u, 2.0 * u, 31.0 * u, 31.0 * u) if n < 48 else (1.5 * u, 4.5 * u, 30.5 * u, 30.5 * u)
    page(d, u, n, x0, y0, x1, y1, lw)
    hy = y0 + (7.5 if small else 6.0) * u
    heading(d, x0, y0, x1, hy, u, hexc(DAYS[1]))
    d.rounded_rectangle((x0, y0, x1, y1), 2.6 * u, outline=INK, width=lw)
    if n >= 48:
        rings(d, u, x0, x1, y0, 4 if n >= 64 else 3)
        paste_pic(im, "disc", (x0 + 1.5 * u, hy + 1.2 * u, x1 - 1.5 * u, y1 - 1.0 * u))
    else:
        disc_vec(d, 16 * u, (hy + y1) / 2 - 1.0 * u, 12.6 * u, 7.6 * u, 2.6 * u, max(S, round((1.3 if small else 0.7) * u)), rings=n >= 24)


def d_app(im, d, n, u, S):
    small = n <= 24
    lw = lwidth(n, u, S)
    x0, y0, x1, y1 = 1.0 * u, 1.0 * u, 31.0 * u, 31.0 * u
    r = 6.0 * u
    if n >= 48:
        d.rounded_rectangle((x0 + 0.5 * u, y0 + 0.8 * u, x1 + 0.5 * u, y1 + 0.8 * u), r, fill=(0, 0, 0, 60))
    d.rounded_rectangle((x0, y0, x1, y1), r, fill=PAPER)
    by0 = y1 - (8.0 if small else 6.5) * u
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((x0, y0, x1, y1), r, fill=255)
    row = Image.new("RGBA", im.size, (0, 0, 0, 0))
    week_row(ImageDraw.Draw(row), x0, x1, by0, y1)
    row.putalpha(Image.fromarray(np.minimum(np.asarray(row.getchannel("A")), np.asarray(mask))))
    im.alpha_composite(row)
    d.rounded_rectangle((x0, y0, x1, y1), r, outline=INK, width=lw)
    if n >= 48:
        paste_pic(im, "disc", (3.0 * u, 3.0 * u, 20.0 * u, by0 - 4.0 * u))
        paste_pic(im, "car", (12.5 * u, by0 - 9.5 * u, 29.0 * u, by0 - 0.8 * u))
    else:
        disc_vec(d, 16 * u, (y0 + by0) / 2 - 0.6 * u, 11.5 * u, 7.0 * u, 2.4 * u, max(S, round((1.3 if small else 0.7) * u)), rings=n >= 24)


def d_seven(im, d, n, u, S):
    small = n <= 24
    lw = lwidth(n, u, S)
    x0, y0, x1, y1 = (1.0 * u, 2.0 * u, 31.0 * u, 31.0 * u) if n < 48 else (1.5 * u, 4.5 * u, 30.5 * u, 30.5 * u)
    page(d, u, n, x0, y0, x1, y1, lw)
    hy = y0 + (7.0 if small else 6.0) * u
    heading(d, x0, y0, x1, hy, u, RED)
    if n >= 32:
        week_row(d, x0 + lw * 0.5, x1 - lw * 0.5, hy, hy + 1.6 * u)
    d.rounded_rectangle((x0, y0, x1, y1), 2.6 * u, outline=INK, width=lw)
    if n >= 48:
        rings(d, u, x0, x1, y0, 4 if n >= 64 else 3)
    from PIL import ImageFont
    face = "NotoSans-Regular.ttf" if os.environ.get("SEVEN_WEIGHT") == "regular" else "NotoSans-Bold.ttf"
    top = hy + (2.4 if n >= 32 else 1.0) * u
    bot = y1 - (1.6 if n >= 32 else 1.0) * u
    want = bot - top
    f = ImageFont.truetype(os.path.join(FONTS, face), 100)
    bb = f.getbbox("7")
    size = 100 * want / (bb[3] - bb[1])
    f = ImageFont.truetype(os.path.join(FONTS, face), max(8, round(size)))
    bb = f.getbbox("7")
    cx = (x0 + x1) / 2
    d.text((cx - (bb[0] + bb[2]) / 2, top - bb[1]), "7", font=f, fill=INK)


DRAW = {"sheet": d_sheet, "week": d_week, "grid": d_grid, "disc": d_disc, "app": d_app, "seven": d_seven}


def draw(design, n):
    S = 8
    N = n * S
    im = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    DRAW[design](im, ImageDraw.Draw(im), n, N / 32.0, S)
    return im.resize((n, n), Image.BOX)


def ico(images, path):
    blobs = []
    for im in images:
        n = im.width
        if n >= 256:
            b = io.BytesIO()
            im.save(b, "PNG", optimize=True)
            blobs.append(b.getvalue())
            continue
        px = im.tobytes("raw", "BGRA")
        rows = [px[y * n * 4:(y + 1) * n * 4] for y in range(n)][::-1]
        mask_row = ((n + 31) // 32) * 4
        hdr = struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, n * n * 4 + mask_row * n, 0, 0, 0, 0)
        blobs.append(hdr + b"".join(rows) + b"\0" * mask_row * n)
    out = struct.pack("<HHH", 0, 1, len(images))
    off = 6 + 16 * len(images)
    for im, b in zip(images, blobs):
        n = im.width
        out += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(b), off)
        off += len(b)
    with open(path, "wb") as f:
        f.write(out + b"".join(blobs))


def write_set(design, outd):
    os.makedirs(outd, exist_ok=True)
    ims = [draw(design, n) for n in SIZES]
    for n, im in zip(SIZES, ims):
        im.save(os.path.join(outd, "sgw-%d.png" % n), optimize=True)
    ico(ims, os.path.join(outd, "SeriousGamesWeek.ico"))
    for n in PNG_ONLY:
        draw(design, n).save(os.path.join(outd, "sgw-%d.png" % n), optimize=True)
    return dict(zip(SIZES, ims))


def contact(sets, path):
    from PIL import ImageFont
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf", 22)
    except Exception:
        font = None
    RH = 310
    W = 1900
    sheet = Image.new("RGBA", (W, RH * len(sets) + 20), (255, 255, 255, 255))
    d = ImageDraw.Draw(sheet)
    for r, (name, ims) in enumerate(sets):
        y = 10 + r * RH
        d.text((14, y + 2), "%d  %s" % (r + 1, name), fill=(20, 20, 20), font=font)
        for bgc, x0 in (((251, 248, 240, 255), 14), ((36, 40, 48, 255), 560)):
            sheet.paste(Image.new("RGBA", (530, 266), bgc), (x0, y + 36))
            x = x0 + 12
            for n in (16, 32, 48, 256):
                sheet.alpha_composite(ims[n], (x, y + 36 + (266 - n) // 2))
                x += n + 14
        x = 1104
        for n in (16, 32):
            big = ims[n].resize((n * 4, n * 4), Image.NEAREST)
            sheet.paste(Image.new("RGBA", (big.width + 12, big.height + 12), (251, 248, 240, 255)), (x, y + 36))
            sheet.alpha_composite(big, (x + 6, y + 42))
            x += big.width + 24
        tx, ty = 1104, y + 230
        sheet.paste(Image.new("RGBA", (760, 52), (32, 32, 36, 255)), (tx, ty))
        for i in range(6):
            cx = tx + 30 + i * 52
            if i == 2:
                sheet.alpha_composite(ims[24], (cx, ty + 12))
                d.rectangle((cx + 4, ty + 44, cx + 20, ty + 46), fill=(120, 170, 230))
            else:
                d.rounded_rectangle((cx + 2, ty + 14, cx + 22, ty + 34), 4, fill=(70, 74, 82) if i % 2 else (90, 96, 108))
        sheet.alpha_composite(ims[32], (tx + 400, ty + 10))
        d.text((tx + 442, ty + 18), "taskbar: 24 px (100 %), 32 px (125 %)", fill=(210, 210, 210))
    sheet.convert("RGB").save(path)


def main():
    icon_dir = sys.argv[1]
    if len(sys.argv) > 2:
        outd = sys.argv[2]
        sets = [(name, write_set(name, os.path.join(outd, "%d-%s" % (k + 1, name)))) for k, name in enumerate(DESIGNS)]
        contact(sets, os.path.join(outd, "contact.png"))
        print("wrote", outd)
        return
    design = open(os.path.join(icon_dir, "DESIGN")).read().split()[0]
    write_set(design, icon_dir)
    print("wrote", icon_dir, "design", design)


main()

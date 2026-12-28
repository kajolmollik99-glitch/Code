#!/usr/bin/env python3
"""Render 720x1280 24fps 15s viral-style reel frames with Pillow."""
import math, os, shutil
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops

DIR = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(DIR, "frames720")
FPS, DUR, W, H = 24, 15, 720, 1280
FONT_B = "/data/user/0/com.oc.ide/files/usr/share/fonts/TTF/DejaVuSans-Bold.ttf"

shutil.rmtree(OUT, ignore_errors=True)
os.makedirs(OUT, exist_ok=True)

_fonts = {}
def font(size):
    size = max(8, int(size))
    if size not in _fonts:
        _fonts[size] = ImageFont.truetype(FONT_B, size)
    return _fonts[size]

def clamp(x, a=0.0, b=1.0):
    return max(a, min(b, x))

def ease(x):
    x = clamp(x)
    return 1 - (1 - x) ** 3

def back_out(x):
    x = clamp(x)
    c1 = 1.70158
    c3 = c1 + 1
    return 1 + c3 * (x - 1) ** 3 + c1 * (x - 1) ** 2

def rnd(n):
    s = math.sin(n * 127.1 + 311.7) * 43758.5453
    return s - math.floor(s)

def fit_size(draw, text, size, max_w):
    while size > 10:
        bb = draw.textbbox((0, 0), text, font=font(size), stroke_width=0)
        if bb[2] - bb[0] <= max_w:
            break
        size *= 0.94
    return int(size)

# ---------- static assets ----------
base = Image.new("RGB", (W, H))
bd = ImageDraw.Draw(base)
for y in range(H):
    p = y / H
    r = int(8 + 10 * p)
    g = int(8 + 6 * (1 - abs(p - 0.5) * 2))
    b = int(22 + 18 * p)
    bd.line([(0, y), (W, y)], fill=(r, g, b))

vig = Image.radial_gradient("L").resize((W, H))
vig = vig.point(lambda v: int(clamp((v - 90) / 165) * 165))
vig_rgba = Image.new("RGBA", (W, H), (0, 0, 0, 0))
vig_rgba.putalpha(vig)

# gradient strip for gradient text
grad_img = Image.new("RGB", (W, H))
gd = ImageDraw.Draw(grad_img)
for x in range(W):
    p = x / (W - 1)
    c = (int(0 + (255 - 0) * p), int(229 + (46 - 229) * p), int(255 + (147 - 255) * p))
    gd.line([(x, 0), (x, H)], fill=c)

# ---------- drawing helpers ----------
def text_layer(size, text, fill=None, stroke_w=0, stroke_fill=None, gradient=False, max_w=None, draw_ref=None):
    """Return RGBA layer bbox-trimmed with rendered text; caller pastes centered."""
    sz = size
    if max_w and draw_ref:
        sz = fit_size(draw_ref, text, size, max_w)
    f = font(sz)
    tmp = ImageDraw.Draw(Image.new("RGBA", (10, 10)))
    bb = tmp.textbbox((0, 0), text, font=f, stroke_width=stroke_w, anchor="lt")
    tw, th = bb[2] - bb[0], bb[3] - bb[1]
    pad = stroke_w + 8
    layer = Image.new("RGBA", (tw + pad * 2, th + pad * 2), (0, 0, 0, 0))
    mask = Image.new("L", layer.size, 0)
    md = ImageDraw.Draw(mask)
    md.text((pad - bb[0], pad - bb[1]), text, font=f, fill=255, stroke_width=stroke_w, stroke_fill=255, anchor="lt")
    if gradient:
        crop = grad_img.crop((0, 0, layer.size[0], layer.size[1]))
        layer.paste(crop, (0, 0), mask)
    else:
        col = Image.new("RGBA", layer.size, fill)
        layer = Image.composite(col, Image.new("RGBA", layer.size, (0, 0, 0, 0)), mask)
        if stroke_w and stroke_fill:
            smask = Image.new("L", layer.size, 0)
            sd = ImageDraw.Draw(smask)
            sd.text((pad - bb[0], pad - bb[1]), text, font=f, fill=0, stroke_width=stroke_w, stroke_fill=255, anchor="lt")
            sc = Image.new("RGBA", layer.size, stroke_fill)
            layer = Image.composite(sc, layer, smask)
    return layer, sz

def put_text(canvas, cx, cy, text, size, fill=(255, 255, 255, 255), stroke_w=0, stroke_fill=None,
             gradient=False, max_w=None, scale=1.0, opacity=1.0, rot=0.0):
    if opacity <= 0 or scale <= 0.01:
        return
    sz = max(8, int(size * scale))
    dr = ImageDraw.Draw(canvas)
    if max_w:
        sz = fit_size(dr, text, sz, max_w)
    f = font(sz)
    tmp = ImageDraw.Draw(Image.new("RGBA", (10, 10)))
    bb = tmp.textbbox((0, 0), text, font=f, stroke_width=stroke_w, anchor="mm")
    tw, th = bb[2] - bb[0], bb[3] - bb[1]
    pad = stroke_w + 8
    layer = Image.new("RGBA", (tw + pad * 2, th + pad * 2), (0, 0, 0, 0))
    mask = Image.new("L", layer.size, 0)
    md = ImageDraw.Draw(mask)
    md.text((layer.size[0] // 2, layer.size[1] // 2), text, font=f, fill=255, anchor="mm",
            stroke_width=stroke_w, stroke_fill=255)
    if gradient:
        crop = grad_img.crop((0, 0, layer.size[0], layer.size[1]))
        layer.paste(crop, (0, 0), mask)
    else:
        if stroke_w and stroke_fill:
            # outline only: fill transparent, stroke colored
            md2 = ImageDraw.Draw(layer)
            md2.text((layer.size[0] // 2, layer.size[1] // 2), text, font=f, fill=(0, 0, 0, 0), anchor="mm",
                     stroke_width=stroke_w, stroke_fill=stroke_fill)
        else:
            col = Image.new("RGBA", layer.size, fill)
            layer = Image.composite(col, Image.new("RGBA", layer.size, (0, 0, 0, 0)), mask)
    if rot:
        layer = layer.rotate(rot, resample=Image.BICUBIC, expand=True)
    if opacity < 1.0:
        a = layer.getchannel("A").point(lambda v: int(v * opacity))
        layer.putalpha(a)
    canvas.alpha_composite(layer, (int(cx - layer.size[0] // 2), int(cy - layer.size[1] // 2)))

def rounded_card(canvas, x, y, w, h, fill=(255, 255, 255, 22), outline=(255, 255, 255, 70), radius=28, outline_w=2):
    ov = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(ov)
    d.rounded_rectangle([x, y, x + w, y + h], radius=radius, fill=fill, outline=outline, width=outline_w)
    canvas.alpha_composite(ov)

def banner(canvas, cx, cy, text, size, scale=1.0, rot=-3, opacity=1.0):
    if opacity <= 0 or scale <= 0.01:
        return
    sz = int(size * scale)
    f = font(sz)
    tmp = ImageDraw.Draw(Image.new("RGBA", (10, 10)))
    bb = tmp.textbbox((0, 0), text, font=f, anchor="mm")
    tw, th = bb[2] - bb[0], bb[3] - bb[1]
    pw, ph = tw + 90, th + 70
    lay = Image.new("RGBA", (pw, ph), (0, 0, 0, 0))
    # gradient fill pill
    pill = Image.new("L", (pw, ph), 0)
    pd = ImageDraw.Draw(pill)
    pd.rounded_rectangle([0, 0, pw - 1, ph - 1], radius=26, fill=255)
    gr = Image.new("RGBA", (pw, ph))
    gdr = ImageDraw.Draw(gr)
    for x in range(pw):
        p = x / max(1, pw - 1)
        gdr.line([(x, 0), (x, ph)], fill=(int(255 + (255 - 255) * p), int(46 + (122 - 46) * p), int(147 + (0 - 147) * p), 255))
    lay = Image.composite(gr, lay, pill)
    td = ImageDraw.Draw(lay)
    td.text((pw // 2, ph // 2), text, font=f, fill=(255, 255, 255, 255), anchor="mm")
    if rot:
        lay = lay.rotate(rot, resample=Image.BICUBIC, expand=True)
    if opacity < 1:
        a = lay.getchannel("A").point(lambda v: int(v * opacity))
        lay.putalpha(a)
    canvas.alpha_composite(lay, (int(cx - lay.size[0] // 2), int(cy - lay.size[1] // 2)))

# ---------- scene renderers ----------
def scene1(lt):
    def build(c):
        p = back_out(lt / 0.22)
        beat = 1.06 if (lt % 0.46875) < 0.06 else 1.0
        s = (0.72 + 0.28 * p) * beat
        rot = (1 - p) * 5
        put_text(c, 360, 300, "POV: YOU WANT VIRAL", 32, fill=(0, 229, 255, 255), scale=s, opacity=ease(lt / 0.15))
        a = back_out((lt - 0.0) / 0.28)
        put_text(c, 360 + rnd(int(lt * 80)) * 0, 500, "STOP", 250, gradient=True, max_w=660, scale=max(0.01, a) * s, rot=rot)
        b = back_out((lt - 0.18) / 0.28)
        put_text(c, 360, 730, "SCROLL", 250, stroke_w=6, stroke_fill=(255, 255, 255, 255), max_w=660, scale=max(0.01, b) * s, rot=rot)
        so = ease((lt - 0.55) / 0.3)
        put_text(c, 360, 930 + (1 - so) * 40, "THIS CHANGES EVERYTHING", 42, fill=(255, 233, 246, 255), max_w=650, opacity=so, scale=s)
    return build, 22

def scene2(lt):
    def build(c):
        h = back_out(lt / 0.28)
        put_text(c, 360, 250, "THE FORMULA", 32, fill=(0, 229, 255, 255), opacity=ease(lt / 0.15))
        put_text(c, 360, 400, "3 SECRETS", 150, gradient=True, max_w=640, scale=max(0.01, h))
        items = [("1", "HOOK IN 1s", "stop the thumb instantly"),
                 ("2", "FAST CUTS", "new frame every 0.8s"),
                 ("3", "SEND CTA", "end with one clear ask")]
        for i, (n, title, sub) in enumerate(items):
            a = back_out((lt - 0.3 - i * 0.32) / 0.28)
            op = clamp((lt - 0.3 - i * 0.32) / 0.14)
            if op <= 0:
                continue
            y = 570 + i * 205
            dx = (1 - a) * 520
            x = int(60 + dx)
            rounded_card(c, x, y, 600, 175, radius=28, fill=(255, 255, 255, 24), outline=(255, 255, 255, 80))
            # number bubble
            ov = Image.new("RGBA", c.size, (0, 0, 0, 0))
            od = ImageDraw.Draw(ov)
            od.ellipse([x + 26, y + 42, x + 126, y + 142], fill=(0, 229, 255, 255))
            od.ellipse([x + 60, y + 42, x + 126, y + 142], fill=(124, 58, 237, 255))
            c.alpha_composite(ov)
            put_text(c, x + 76, y + 92, n, 54, fill=(255, 255, 255, 255), opacity=op)
            put_text(c, x + 150 + 170, y + 62, title, 40, fill=(255, 255, 255, 255), max_w=430, opacity=op)
            put_text(c, x + 150 + 170, y + 120, sub, 26, fill=(207, 233, 255, 255), max_w=430, opacity=op, scale=1.0)
    return build, 8

def scene3(lt):
    def build(c):
        put_text(c, 360, 250, "WORKFLOW", 32, fill=(0, 229, 255, 255))
        x1 = (1 - back_out(lt / 0.25)) * -560
        x2 = (1 - back_out((lt - 0.18) / 0.25)) * 560
        gl = lt < 0.12 or (0.42 < lt < 0.48)
        jx = (rnd(int(lt * 240)) - 0.5) * 34 if gl else 0
        put_text(c, 360 + x1 + jx, 480, "BUILD", 170, stroke_w=6, stroke_fill=(255, 255, 255, 255), max_w=660)
        put_text(c, 360 + x2 + jx, 670, "ONCE", 170, gradient=True, max_w=660)
        so = ease((lt - 0.5) / 0.25)
        put_text(c, 360, 850, "auto-generate reels daily", 40, fill=(255, 233, 246, 255), max_w=650, opacity=so)
        banner(c, 360, 1010, "ZERO EDITING SKILL", 38, scale=max(0.01, back_out((lt - 0.85) / 0.28)))
    return build, 6

def scene4(lt):
    def build(c):
        h = back_out(lt / 0.28)
        put_text(c, 360, 240, "THE RESULT", 32, fill=(0, 229, 255, 255))
        put_text(c, 360, 400, "NEXT", 130, max_w=640, scale=max(0.01, h))
        put_text(c, 360, 550, "LEVEL", 130, gradient=True, max_w=640, scale=max(0.01, h))
        hs = [0.18, 0.3, 0.46, 0.68, 0.95]
        base_y = 1030
        x0, total_w, gap = 70, 580, 22
        bw = (total_w - gap * 4) / 5
        ov = Image.new("RGBA", c.size, (0, 0, 0, 0))
        od = ImageDraw.Draw(ov)
        for i, hv in enumerate(hs):
            g = ease((lt - 0.18 - i * 0.09) / 0.45)
            bh = max(4, hv * 400 * g)
            x = x0 + i * (bw + gap)
            # vertical gradient bar via mask + gradient strip
            bar_mask = Image.new("L", (int(bw), int(bh)), 0)
            ImageDraw.Draw(bar_mask).rounded_rectangle([0, 0, int(bw) - 1, int(bh) - 1], radius=12, fill=255)
            grad_bar = Image.new("RGBA", (int(bw), int(bh)))
            gb = ImageDraw.Draw(grad_bar)
            for yy in range(int(bh)):
                p = yy / max(1, int(bh) - 1)  # 0 top .. 1 bottom
                if p < 0.6:
                    q = p / 0.6
                    col = (int(0 + (124 - 0) * q), int(229 + (58 - 229) * q), int(255 + (237 - 255) * q), 255)
                else:
                    q = (p - 0.6) / 0.4
                    col = (int(124 + (255 - 124) * q), int(58 + (46 - 58) * q), int(237 + (147 - 237) * q), 255)
                gb.line([(0, yy), (int(bw), yy)], fill=col)
            ov.paste(grad_bar, (int(x), int(base_y - bh)), bar_mask)
        c.alpha_composite(ov)
        val = int(ease((lt - 0.18) / 1.3) * 128000)
        put_text(c, 360, 1130, f"{val:,}", 96, gradient=True, max_w=620)
    return build, 6

def scene5(lt):
    def build(c):
        put_text(c, 360, 260, "ONE COMMAND", 32, fill=(0, 229, 255, 255))
        gl = lt < 0.16 or (0.5 < lt < 0.57)
        j1 = (rnd(int(lt * 240)) - 0.5) * 46 if gl else 0
        j2 = (rnd(int(lt * 260) + 7) - 0.5) * 46 if gl else 0
        put_text(c, 360 - 14 + j1, 500, "MAKE", 230, max_w=660)
        put_text(c, 360 + 14 + j2, 740, "REELS", 230, gradient=True, max_w=660)
        banner(c, 360, 980, "15s · 9:16 · 720p", 40, scale=max(0.01, back_out((lt - 0.65) / 0.28)))
    return build, 14

def scene6(lt):
    def build(c):
        put_text(c, 360, 250, "SAVE THIS", 32, fill=(0, 229, 255, 255))
        put_text(c, 360, 470, "FOLLOW", 150, max_w=640, scale=max(0.01, back_out(lt / 0.28)))
        put_text(c, 360, 660, "PART 2", 140, stroke_w=6, stroke_fill=(255, 255, 255, 255), max_w=640, scale=max(0.01, back_out((lt - 0.15) / 0.28)))
        bob = math.sin(lt * 7) * 18
        put_text(c, 360, 880 + bob, "↓", 130, gradient=True, scale=max(0.01, back_out((lt - 0.35) / 0.28)))
        put_text(c, 360, 1080, "@your.handle", 44, fill=(0, 229, 255, 255), opacity=ease((lt - 0.7) / 0.3))
    return build, 4

SCENES = [(0, 2.4, scene1), (2.4, 5.2, scene2), (5.2, 7.8, scene3),
          (7.8, 10.6, scene4), (10.6, 12.6, scene5), (12.6, 15.01, scene6)]

TOTAL = FPS * DUR
for i in range(TOTAL):
    T = i / FPS
    # background blobs at half res
    sw, sh = W // 2, H // 2
    blobs = Image.new("RGB", (sw, sh), (0, 0, 0))
    bdr = ImageDraw.Draw(blobs)
    def blob(cx, cy, r, col):
        bdr.ellipse([cx - r, cy - r, cx + r, cy + r], fill=col)
    blob(100 + math.sin(T * 0.9) * 60, 150 + math.cos(T * 0.7) * 50, 220 * (1 + 0.15 * math.sin(T * 1.3)), (255, 46, 147))
    blob(590 + math.cos(T * 0.8) * 70, 620 + math.sin(T * 0.6) * 60, 220 * (1 + 0.12 * math.cos(T * 1.1)), (0, 229, 255))
    blob(170 + math.sin(T * 1.1 + 1) * 50, 1120 + math.cos(T * 0.9 + 2) * 45, 200, (124, 58, 237))
    blobs = blobs.filter(ImageFilter.GaussianBlur(48)).resize((W, H), Image.BILINEAR)
    bg = ImageChops.screen(base, blobs)

    # subtle moving grid (alpha overlay)
    grid = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grid)
    gx = (T * 45) % 60
    gy = (T * 70) % 60
    for x in range(int(gx) - 60, W, 60):
        gd.line([(x, 0), (x, H)], fill=(255, 255, 255, 16), width=1)
    for y in range(int(gy) - 60, H, 60):
        gd.line([(0, y), (W, y)], fill=(255, 255, 255, 16), width=1)

    canvas = bg.convert("RGBA")
    canvas.alpha_composite(grid)
    canvas.alpha_composite(vig_rgba)

    # scene
    for s, e, fn in SCENES:
        if s <= T < e:
            lt = T - s
            build, amp = fn(lt)
            # shake layer: render scene onto overlay then offset
            layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
            build(layer)
            sx = int((rnd(T * 31) - 0.5) * amp)
            sy = int((rnd(T * 31 + 9) - 0.5) * amp)
            canvas.alpha_composite(layer, (sx, sy))
            break

    # HUD
    hud = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    dr = ImageDraw.Draw(hud)
    dr.rounded_rectangle([36, 32, 150, 78], radius=23, fill=(255, 255, 255, 36), outline=(255, 255, 255, 90), width=2)
    dr.rounded_rectangle([578, 32, 684, 78], radius=23, fill=(255, 255, 255, 36), outline=(255, 255, 255, 90), width=2)
    canvas.alpha_composite(hud)
    put_text(canvas, 93, 55, "REELS", 26, fill=(255, 255, 255, 235))
    put_text(canvas, 631, 55, f"0:{int(T):02d}", 26, fill=(255, 255, 255, 235))
    # progress bar
    hbar = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    dr = ImageDraw.Draw(hbar)
    pw = int(W * clamp(T / DUR))
    if pw > 0:
        dr.rounded_rectangle([0, 0, pw, 10], radius=5, fill=(0, 229, 255, 255))
        dr.rounded_rectangle([max(0, pw - 40), 0, pw, 10], radius=5, fill=(255, 46, 147, 255))
    canvas.alpha_composite(hbar)

    canvas.convert("RGB").save(f"{OUT}/f_{i:04d}.png", compress_level=1)
    if i % 24 == 0:
        print(f"frame {i}/{TOTAL}", flush=True)

print("done", TOTAL, flush=True)

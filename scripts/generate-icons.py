#!/usr/bin/env python3
"""Generate Dock-optimized flat 2D Dark & Light Ansuz (ᚨ) Runic VLC Cone × 'A' icons for macOS."""

import math
import os
import shutil
import subprocess
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
PREVIEW_DIR = os.environ.get("ANSUZ_ICON_PREVIEW_DIR", "")
os.makedirs(ASSETS, exist_ok=True)


def make_superellipse_mask(size: int, box: int, n: float = 4.6) -> Image.Image:
    ss = 2
    S = size * ss
    B = box * ss
    half = B / 2.0
    cx = cy = S / 2.0
    mask = Image.new("L", (S, S), 0)
    px = mask.load()
    margin = int((S - B) / 2) - 4
    inv_half = 1.0 / half
    for y in range(max(0, margin), min(S, S - margin)):
        dy = abs((y + 0.5 - cy) * inv_half)
        if dy > 1.02:
            continue
        dyn = dy ** n
        for x in range(max(0, margin), min(S, S - margin)):
            dx = abs((x + 0.5 - cx) * inv_half)
            val = (dx ** n) + dyn
            if val <= 0.992:
                px[x, y] = 255
            elif val < 1.008:
                t = (1.008 - val) / 0.016
                px[x, y] = int(max(0, min(255, round(t * 255))))
    return mask.resize((size, size), Image.Resampling.LANCZOS)


MASK_1024 = make_superellipse_mask(1024, 824, n=4.6)
RIM_MASK = ImageChops.subtract(MASK_1024, MASK_1024.filter(ImageFilter.MinFilter(5)))
SHADOW_ALPHA = MASK_1024.filter(ImageFilter.GaussianBlur(22))


def line_intersect(p1, p2, p3, p4):
    x1, y1 = p1
    x2, y2 = p2
    x3, y3 = p3
    x4, y4 = p4
    den = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4)
    if abs(den) < 1e-6:
        return p1
    t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / den
    return (x1 + t * (x2 - x1), y1 + t * (y2 - y1))


def lerp(a, b, t: float):
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def draw_blade(draw: ImageDraw.ImageDraw, p0, p1, w_mid: float, col, tip0=0.18, tip1=0.18, steps=28):
    """Calligraphic carved runic blade stroke swelling boldly in the middle and tapering to razor tips."""
    x0, y0 = p0
    x1, y1 = p1
    dx, dy = x1 - x0, y1 - y0
    L = math.hypot(dx, dy)
    if L < 1e-6:
        return
    nx, ny = -dy / L, dx / L
    left_pts, right_pts = [], []
    for i in range(steps + 1):
        t = i / steps
        x = x0 + dx * t
        y = y0 + dy * t
        if t < tip0:
            wf = math.sin((t / max(tip0, 1e-4)) * (math.pi / 2.0)) ** 0.85
        elif t > 1.0 - tip1:
            wf = math.sin(((1.0 - t) / max(tip1, 1e-4)) * (math.pi / 2.0)) ** 0.85
        else:
            wf = 1.0
        hw = (w_mid * 0.5) * wf
        left_pts.append((x + nx * hw, y + ny * hw))
        right_pts.append((x - nx * hw, y - ny * hw))
    draw.polygon(left_pts + list(reversed(right_pts)), fill=col)


def draw_curved_blade(draw: ImageDraw.ImageDraw, p0, pc, p1, w_mid: float, col, tip0=0.26, tip1=0.14, steps=36):
    """Quadratic Bezier tapered runic blade stroke for the sweeping upper-left Ansuz slash."""
    left_pts, right_pts = [], []
    for i in range(steps + 1):
        t = i / steps
        mt = 1.0 - t
        x = mt * mt * p0[0] + 2 * mt * t * pc[0] + t * t * p1[0]
        y = mt * mt * p0[1] + 2 * mt * t * pc[1] + t * t * p1[1]
        tx = 2 * mt * (pc[0] - p0[0]) + 2 * t * (p1[0] - pc[0])
        ty = 2 * mt * (pc[1] - p0[1]) + 2 * t * (p1[1] - pc[1])
        L = math.hypot(tx, ty)
        if L < 1e-6:
            continue
        nx, ny = -ty / L, tx / L
        if t < tip0:
            wf = math.sin((t / max(tip0, 1e-4)) * (math.pi / 2.0)) ** 0.85
        elif t > 1.0 - tip1:
            wf = math.sin(((1.0 - t) / max(tip1, 1e-4)) * (math.pi / 2.0)) ** 0.85
        else:
            wf = 1.0
        hw = (w_mid * 0.5) * wf
        left_pts.append((x + nx * hw, y + ny * hw))
        right_pts.append((x - nx * hw, y - ny * hw))
    draw.polygon(left_pts + list(reversed(right_pts)), fill=col)


def render_ansuz_runic_cone(variant: str) -> Image.Image:
    """
    2048x2048 supersampled flat 2D Ansuz (ᚨ) icon:
    Dynamic tilted VLC traffic cone with crisp white reflective stripe and angled base bar,
    carved central 'A' prism counter, and three razor-tapered piercing calligraphic rune blades
    framed inside a minimalist arcane ring.
    """
    S = 2048
    cx = cy = S / 2.0

    # 1. Studio radial gradient tile
    if variant == "dark":
        c0, c1 = (34, 37, 46), (13, 14, 19)
    else:
        c0, c1 = (244, 247, 252), (208, 215, 230)
    g = Image.new("RGBA", (256, 256))
    gp = g.load()
    for y in range(256):
        for x in range(256):
            t = min(1.0, math.hypot((x - 128) / 144.0, (y - 116) / 144.0))
            t = t * t * (3 - 2 * t)
            gp[x, y] = tuple(int(c0[i] + (c1[i] - c0[i]) * t) for i in range(3)) + (255,)
    bg = g.resize((S, S), Image.Resampling.BICUBIC)

    # Warm ambient arcane glow + subtle circular halo
    aura_col = (255, 118, 0, 56) if variant == "dark" else (255, 122, 0, 22)
    aura = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(aura, "RGBA").ellipse([cx - 600, cy - 600, cx + 600, cy + 600], fill=aura_col)
    bg = Image.alpha_composite(bg, aura.filter(ImageFilter.GaussianBlur(145)))

    d_bg = ImageDraw.Draw(bg, "RGBA")
    ring_col = (100, 110, 136, 118) if variant == "dark" else (140, 150, 174, 150)
    d_bg.ellipse([cx - 732, cy - 732, cx + 732, cy + 732], outline=ring_col, width=18)

    # 2. Exact tilted Runic Cone-A geometry
    def pt(nx: float, ny: float):
        return (170.0 + nx * 1708.0, 185.0 + ny * 1670.0)

    apex = pt(0.39, 0.04)
    leg_l_bot = pt(0.24, 0.78)
    leg_r_bot = pt(0.69, 0.56)

    # Subtle rounded cone crown (blends sharp runic peak with authentic VLC cone apex)
    crown_l = lerp(apex, leg_l_bot, 0.045)
    crown_r = lerp(apex, leg_r_bot, 0.045)
    crown_pts = []
    for i in range(17):
        t = i / 16.0
        mt = 1.0 - t
        x = mt * mt * crown_l[0] + 2 * mt * t * apex[0] + t * t * crown_r[0]
        y = mt * mt * crown_l[1] + 2 * mt * t * apex[1] + t * t * crown_r[1]
        crown_pts.append((x, y))
    cone_poly = crown_pts + [leg_r_bot, leg_l_bot]

    # Tilted flat VLC cone base bar sweeping up-right
    b_lt = pt(0.13, 0.83)
    b_lb = pt(0.18, 0.94)
    b_rt = pt(0.91, 0.45)
    b_rb = pt(0.95, 0.55)
    base_poly = [b_lt, b_rt, b_rb, b_lb]

    # Three signature piercing calligraphic rune blades
    slash_bl = pt(0.04, 0.86)
    slash_tr = pt(0.58, 0.06)
    up_l = pt(0.12, 0.21)
    up_c = pt(0.35, 0.23)
    up_r = pt(0.62, 0.34)
    mid_l = pt(0.21, 0.45)
    mid_r = b_rt

    # Carved central 'A' counter prism between upper-left blade and horizontal crossbar
    # (expanded slightly horizontally so antialiasing leaves zero stray hairline along cone slopes)
    c_tl = line_intersect(apex, leg_l_bot, up_l, up_r)
    c_tr = line_intersect(apex, leg_r_bot, up_l, up_r)
    c_bl = line_intersect(apex, leg_l_bot, mid_l, mid_r)
    c_br = line_intersect(apex, leg_r_bot, mid_l, mid_r)
    band_quad = [
        (c_tl[0] - 28.0, c_tl[1]),
        (c_tr[0] + 28.0, c_tr[1]),
        (c_br[0] + 28.0, c_br[1]),
        (c_bl[0] - 28.0, c_bl[1]),
    ]

    cone_mask = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(cone_mask)
    md.polygon(cone_poly, fill=255)
    md.polygon(band_quad, fill=0)

    # Subtle lift drop-shadow behind the orange cone
    sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    sh.paste((0, 0, 0, 96) if variant == "dark" else (24, 32, 52, 56), (0, 20), cone_mask)
    bg = Image.alpha_composite(bg, sh.filter(ImageFilter.GaussianBlur(26)))

    # Rich flat VLC orange gradient fill
    cone_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    cld = ImageDraw.Draw(cone_layer, "RGBA")
    o_top, o_bot = (255, 128, 0), (222, 74, 0)
    for y in range(max(0, int(apex[1]) - 20), min(S, int(leg_l_bot[1]) + 20)):
        t = max(0.0, min(1.0, (y - apex[1]) / max(1.0, leg_l_bot[1] - apex[1])))
        col = tuple(int(o_top[i] + (o_bot[i] - o_top[i]) * t) for i in range(3)) + (255,)
        cld.line([(0, y), (S, y)], fill=col)
    cone_layer.putalpha(cone_mask)
    bg = Image.alpha_composite(bg, cone_layer)

    # Crisp white VLC reflective stripe running parallel to the angled cone base
    stripe_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(stripe_mask).polygon(
        [
            lerp(leg_l_bot, apex, 0.14),
            lerp(leg_r_bot, apex, 0.14),
            lerp(leg_r_bot, apex, 0.28),
            lerp(leg_l_bot, apex, 0.28),
        ],
        fill=255,
    )
    stripe_mask = ImageChops.multiply(stripe_mask, cone_mask)
    stripe_layer = Image.new("RGBA", (S, S), (255, 255, 255, 252))
    stripe_layer.putalpha(stripe_mask)
    bg = Image.alpha_composite(bg, stripe_layer)

    # 3. Tilted flat VLC cone base bar
    d = ImageDraw.Draw(bg, "RGBA")
    base_col = (60, 68, 84, 255) if variant == "dark" else (30, 35, 46, 255)
    d.polygon(base_poly, fill=base_col)
    rim_hl = (104, 114, 134, 255) if variant == "dark" else (238, 108, 0, 255)
    draw_blade(d, b_lt, b_rt, 22, rim_hl, tip0=0.04, tip1=0.04)

    # 4. Razor-tapered piercing calligraphic rune blades (luminous ivory on Dark, crisp obsidian on Light)
    def draw_blades(dr: ImageDraw.ImageDraw, w: float, col):
        draw_blade(dr, slash_bl, slash_tr, w * 1.08, col, tip0=0.18, tip1=0.18)
        draw_curved_blade(dr, up_l, up_c, up_r, w * 0.92, col, tip0=0.26, tip1=0.14)
        draw_blade(dr, mid_l, mid_r, w * 0.98, col, tip0=0.06, tip1=0.14)

    if variant == "dark":
        gl = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        draw_blades(ImageDraw.Draw(gl, "RGBA"), 118, (255, 178, 44, 155))
        bg = Image.alpha_composite(bg, gl.filter(ImageFilter.GaussianBlur(28)))
        draw_blades(ImageDraw.Draw(bg, "RGBA"), 76, (255, 252, 242, 255))
    else:
        draw_blades(ImageDraw.Draw(bg, "RGBA"), 76, (24, 29, 42, 255))

    return bg


def build_macos_icon(variant: str) -> Image.Image:
    art = render_ansuz_runic_cone(variant).resize((824, 824), Image.Resampling.LANCZOS)
    art_canvas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    art_canvas.paste(art, (100, 100))

    rim_color = (255, 255, 255, 44) if variant == "dark" else (0, 0, 0, 32)
    rim_layer = Image.new("RGBA", (1024, 1024), rim_color)
    rim_layer.putalpha(ImageChops.multiply(RIM_MASK, Image.new("L", (1024, 1024), rim_color[3])))
    art_canvas = Image.alpha_composite(art_canvas, rim_layer)
    art_canvas.putalpha(MASK_1024)

    out = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    shadow_opacity = 92 if variant == "dark" else 72
    shadow_layer = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    sh_alpha = SHADOW_ALPHA.point(lambda a: int(a * shadow_opacity / 255))
    shadow_layer.paste((0, 0, 0, 255), (0, 16), sh_alpha)
    out = Image.alpha_composite(out, shadow_layer)
    out = Image.alpha_composite(out, art_canvas)

    out.save(os.path.join(ASSETS, f"icon-{variant}.png"), "PNG", optimize=True)
    out.resize((256, 256), Image.Resampling.LANCZOS).save(
        os.path.join(ASSETS, f"icon-{variant}-256.png"), "PNG", optimize=True
    )
    with open(os.path.join(ASSETS, f"icon-{variant}-96.rgba"), "wb") as f:
        f.write(out.resize((96, 96), Image.Resampling.LANCZOS).tobytes("raw", "RGBA"))

    if PREVIEW_DIR and os.path.isdir(PREVIEW_DIR):
        out.resize((512, 512), Image.Resampling.LANCZOS).save(
            os.path.join(PREVIEW_DIR, f"ansuz-runic-cone-{variant}-squircle.png"), "PNG", optimize=True
        )

    iconset = os.path.join(ASSETS, f"AppIcon-{variant}.iconset")
    if os.path.exists(iconset):
        shutil.rmtree(iconset)
    os.makedirs(iconset)
    sizes = [
        ("icon_16x16.png", 16),
        ("icon_16x16@2x.png", 32),
        ("icon_32x32.png", 32),
        ("icon_32x32@2x.png", 64),
        ("icon_128x128.png", 128),
        ("icon_128x128@2x.png", 256),
        ("icon_256x256.png", 256),
        ("icon_256x256@2x.png", 512),
        ("icon_512x512.png", 512),
        ("icon_512x512@2x.png", 1024),
    ]
    for fname, sz in sizes:
        out.resize((sz, sz), Image.Resampling.LANCZOS).save(os.path.join(iconset, fname), "PNG")

    icns_path = os.path.join(ASSETS, f"AppIcon-{variant}.icns")
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o", icns_path], check=True)
    shutil.rmtree(iconset)
    print(f"Built Ansuz Runic Cone-A {variant}: {icns_path} ({os.path.getsize(icns_path)} bytes)")
    return out


def main():
    dark_out = build_macos_icon("dark")
    light_out = build_macos_icon("light")
    shutil.copy2(os.path.join(ASSETS, "AppIcon-dark.icns"), os.path.join(ASSETS, "AppIcon.icns"))

    if PREVIEW_DIR and os.path.isdir(PREVIEW_DIR):
        dock = Image.new("RGBA", (720, 300), (20, 23, 28, 255))
        ImageDraw.Draw(dock, "RGBA").rectangle([0, 150, 720, 300], fill=(235, 238, 244, 255))
        xs = [28, 178, 266, 334]
        for x, sz in zip(xs, (128, 64, 48, 32)):
            dock.alpha_composite(dark_out.resize((sz, sz), Image.Resampling.LANCZOS), (x, (150 - sz) // 2))
            dock.alpha_composite(light_out.resize((sz, sz), Image.Resampling.LANCZOS), (x, 150 + (150 - sz) // 2))
        for x, sz in zip([386, 536, 624], (128, 64, 48)):
            dock.alpha_composite(light_out.resize((sz, sz), Image.Resampling.LANCZOS), (x, (150 - sz) // 2))
            dock.alpha_composite(dark_out.resize((sz, sz), Image.Resampling.LANCZOS), (x, 150 + (150 - sz) // 2))
        dock.save(os.path.join(PREVIEW_DIR, "ansuz-runic-cone-dock-final.png"), "PNG")
        print("Saved Ansuz Runic Cone-A Dock preview!")


if __name__ == "__main__":
    main()

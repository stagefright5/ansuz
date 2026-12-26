#!/usr/bin/env python3
"""Generate Dock-optimized flat 2D Dark & Light Ansuz (ᚨ) VLC Cone + 'A' hybrid icons for macOS."""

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


def cone_poly_pts(cx: float, tip_y: float, tip_r: float, base_y: float, base_half_w: float):
    tip_arc_cy = tip_y + tip_r
    dy_b = base_y - tip_arc_cy
    dist_c = math.hypot(base_half_w, dy_b)
    phi = math.atan2(dy_b, base_half_w)
    alpha = math.acos(tip_r / dist_c)
    theta_r = phi - alpha
    a_left = -math.pi - theta_r
    a_right = theta_r
    arc_pts = [
        (
            cx + tip_r * math.cos(a_left + (a_right - a_left) * i / 48.0),
            tip_arc_cy + tip_r * math.sin(a_left + (a_right - a_left) * i / 48.0),
        )
        for i in range(49)
    ]
    return arc_pts + [(cx + base_half_w, base_y), (cx - base_half_w, base_y)]


def render_ansuz_cone_a(variant: str) -> Image.Image:
    """
    2048x2048 supersampled flat 2D Ansuz (ᚨ) icon:
    A bold architectural hybrid of a classic striped VLC traffic cone and a capital 'A',
    with the lower white reflective stripe forming the 'A' crossbar, crisp upper counter
    & open lower archway, grounded on a sleek VLC base bar inside a subtle arcane ring.
    """
    S = 2048
    cx = cy = S / 2.0

    # 1. Studio radial gradient backdrop (tuned so white stripes pop on BOTH Dark and Light tiles)
    if variant == "dark":
        c0, c1 = (34, 37, 46), (14, 15, 20)
    else:
        c0, c1 = (242, 245, 251), (206, 213, 228)
    g = Image.new("RGBA", (256, 256))
    gp = g.load()
    for y in range(256):
        for x in range(256):
            t = min(1.0, math.hypot((x - 128) / 144.0, (y - 116) / 144.0))
            t = t * t * (3 - 2 * t)
            gp[x, y] = tuple(int(c0[i] + (c1[i] - c0[i]) * t) for i in range(3)) + (255,)
    bg = g.resize((S, S), Image.Resampling.BICUBIC)

    # 2. Minimalist circular arcane ring + soft warm glow + 2 cardinal amber diamond pips
    ring_cy = cy + 44.0
    aura_col = (255, 118, 0, 48) if variant == "dark" else (255, 122, 0, 20)
    aura = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(aura, "RGBA").ellipse([cx - 540, ring_cy - 540, cx + 540, ring_cy + 540], fill=aura_col)
    bg = Image.alpha_composite(bg, aura.filter(ImageFilter.GaussianBlur(135)))
    draw = ImageDraw.Draw(bg, "RGBA")

    ring_col = (108, 116, 140, 150) if variant == "dark" else (142, 151, 174, 175)
    rad = 720
    draw.ellipse([cx - rad, ring_cy - rad, cx + rad, ring_cy + rad], outline=ring_col, width=20)
    pip_col = (255, 140, 24, 240) if variant == "dark" else (234, 98, 0, 235)
    for sx in (-1, 1):
        px_p, py_p = cx + sx * rad, ring_cy
        p = 36
        draw.polygon([(px_p, py_p - p), (px_p + p, py_p), (px_p, py_p + p), (px_p - p, py_p)], fill=pip_col)

    # 3. Hybrid Flat 2D VLC Traffic Cone × Capital 'A' Silhouette
    tip_y = 284.0
    tip_r = 82.0
    base_y = 1612.0
    base_hw = 588.0
    cone_poly = cone_poly_pts(cx, tip_y, tip_r, base_y, base_hw)

    cone_a_mask = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(cone_a_mask)
    md.polygon(cone_poly, fill=255)
    # Upper triangular 'A' counter window (cleanly centered between the two white VLC stripes)
    md.polygon([(cx, 682.0), (cx + 158.0, 1054.0), (cx - 158.0, 1054.0)], fill=0)
    # Lower open trapezoidal archway between the two tapered 'A' legs
    md.polygon(
        [
            (cx - 220.0, 1228.0),
            (cx + 220.0, 1228.0),
            (cx + 348.0, base_y + 12.0),
            (cx - 348.0, base_y + 12.0),
        ],
        fill=0,
    )

    # Subtle lift shadow beneath the Cone-A silhouette (makes white reflective stripes pop cleanly on Light mode!)
    drop_col = (0, 0, 0, 82) if variant == "dark" else (28, 36, 56, 54)
    drop_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    drop_layer.paste(drop_col, (0, 18), cone_a_mask)
    bg = Image.alpha_composite(bg, drop_layer.filter(ImageFilter.GaussianBlur(24)))

    # Rich vibrant flat VLC orange gradient + crisp dual white reflective stripes
    cone_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    cld = ImageDraw.Draw(cone_layer, "RGBA")
    o_top, o_bot = (254, 120, 0), (224, 78, 0)
    for y in range(int(tip_y) - 4, int(base_y) + 4):
        t = max(0.0, min(1.0, (y - tip_y) / (base_y - tip_y)))
        col = tuple(int(o_top[i] + (o_bot[i] - o_top[i]) * t) for i in range(3)) + (255,)
        cld.line([(0, y), (S, y)], fill=col)

    # Upper crisp white VLC reflective collar (thick enough to read razor-sharp even at 32px)
    cld.rectangle([0, 504, S, 608], fill=(255, 255, 255, 252))
    # Main bold white VLC reflective stripe acting as the architectural crossbar of the 'A'!
    cld.rectangle([0, 1054, S, 1228], fill=(255, 255, 255, 255))

    cone_layer.putalpha(cone_a_mask)
    bg = Image.alpha_composite(bg, cone_layer)
    draw = ImageDraw.Draw(bg, "RGBA")

    # 4. Sleek flat rounded VLC base bar uniting the 'A' feet into an unmistakable traffic cone
    bar_w, bar_h = 1344, 110
    bx0, bx1 = cx - bar_w / 2.0, cx + bar_w / 2.0
    by0, by1 = base_y - 4.0, base_y - 4.0 + bar_h
    if variant == "dark":
        draw.rounded_rectangle([bx0, by0, bx1, by1], radius=44, fill=(60, 66, 80, 255))
        draw.rounded_rectangle([bx0 + 16, by0, bx1 - 16, by0 + 18], radius=9, fill=(90, 98, 116, 255))
    else:
        draw.rounded_rectangle([bx0, by0 + 16, bx1, by1 + 6], radius=44, fill=(224, 96, 0, 255))
        draw.rounded_rectangle([bx0, by0, bx1, by1 - 12], radius=40, fill=(34, 38, 48, 255))

    return bg


def build_macos_icon(variant: str) -> Image.Image:
    art = render_ansuz_cone_a(variant).resize((824, 824), Image.Resampling.LANCZOS)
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
            os.path.join(PREVIEW_DIR, f"ansuz-cone-a-{variant}-squircle.png"), "PNG", optimize=True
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
    print(f"Built Ansuz Cone-A {variant}: {icns_path} ({os.path.getsize(icns_path)} bytes)")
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
        dock.save(os.path.join(PREVIEW_DIR, "ansuz-cone-a-dock-final.png"), "PNG")
        print("Saved Ansuz Cone-A Dock preview!")


if __name__ == "__main__":
    main()

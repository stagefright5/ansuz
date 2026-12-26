#!/usr/bin/env python3
"""Generate Dock-optimized flat 2D Dark & Light Magic Rune x VLC icons for macOS."""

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


def draw_bar(draw: ImageDraw.ImageDraw, p0, p1, w: float, col):
    x0, y0 = p0
    x1, y1 = p1
    dx, dy = x1 - x0, y1 - y0
    L = math.hypot(dx, dy)
    if L < 1e-6:
        return
    nx, ny = -dy / L * (w / 2.0), dx / L * (w / 2.0)
    draw.polygon([(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)], fill=col)


def draw_optimum_rune(draw: ImageDraw.ImageDraw, cx: float, cy: float, scale: float, w: float, col):
    """
    Optimum Nordic Bind-Rune (5 bold strokes — razor-sharp from 16px to 1024px):
    Cleanly proportioned inside the tapered VLC cone with generous orange margins all around,
    using exact mitered outer/inner diamond quads for notch-free vertices at every scale.
    """
    s = scale

    # Full bold vertical stave
    draw_bar(draw, (cx, cy - 320 * s), (cx, cy + 315 * s), w, col)

    # Exact mitered hollow central diamond (Ingwaz / Othala core) — zero corner notches!
    d = 148.0 * s
    miter = w / math.sqrt(2.0)
    d_out = d + miter
    d_in = max(0.0, d - miter)
    o_top = (cx, cy - d_out)
    o_r = (cx + d_out, cy)
    o_bot = (cx, cy + d_out)
    o_l = (cx - d_out, cy)
    i_top = (cx, cy - d_in)
    i_r = (cx + d_in, cy)
    i_bot = (cx, cy + d_in)
    i_l = (cx - d_in, cy)
    for quad in (
        [o_top, o_r, i_r, i_top],
        [o_r, o_bot, i_bot, i_r],
        [o_bot, o_l, i_l, i_bot],
        [o_l, o_top, i_top, i_l],
    ):
        draw.polygon(quad, fill=col)

    # Classic Algiz upward rune prongs (tucked comfortably inside upper tapered cone)
    u_j = (cx, cy - 196 * s)
    draw_bar(draw, u_j, (cx - 98 * s, cy - 294 * s), w, col)
    draw_bar(draw, u_j, (cx + 98 * s, cy - 294 * s), w, col)

    # Classic Othala downward rune legs (collinear with diamond's lower diagonals!)
    b_j = (cx, cy + d)
    draw_bar(draw, b_j, (cx - 156 * s, cy + 304 * s), w, col)
    draw_bar(draw, b_j, (cx + 156 * s, cy + 304 * s), w, col)


def render_optimum_art(variant: str) -> Image.Image:
    # 2048x2048 supersampled render for silky vector antialiasing
    S = 2048
    cx = cy = S / 2.0

    # 1. Studio radial gradient background
    if variant == "dark":
        c0, c1 = (34, 37, 46), (15, 16, 21)
    else:
        c0, c1 = (254, 254, 255), (225, 229, 240)
    g = Image.new("RGBA", (256, 256))
    gp = g.load()
    for y in range(256):
        for x in range(256):
            t = min(1.0, math.hypot((x - 128) / 144.0, (y - 116) / 144.0))
            t = t * t * (3 - 2 * t)
            gp[x, y] = tuple(int(c0[i] + (c1[i] - c0[i]) * t) for i in range(3)) + (255,)
    bg = g.resize((S, S), Image.Resampling.BICUBIC)

    # 2. Clean minimalist circular arcane ring + subtle warm aura + 2 cardinal amber diamond pips
    ring_cy = cy + 44.0
    aura_col = (255, 118, 0, 46) if variant == "dark" else (255, 125, 0, 22)
    aura = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(aura, "RGBA").ellipse([cx - 540, ring_cy - 540, cx + 540, ring_cy + 540], fill=aura_col)
    bg = Image.alpha_composite(bg, aura.filter(ImageFilter.GaussianBlur(135)))
    draw = ImageDraw.Draw(bg, "RGBA")

    ring_col = (108, 116, 140, 150) if variant == "dark" else (158, 166, 188, 165)
    rad = 716
    draw.ellipse([cx - rad, ring_cy - rad, cx + rad, ring_cy + rad], outline=ring_col, width=20)
    pip_col = (255, 140, 24, 235) if variant == "dark" else (238, 104, 0, 225)
    for sx in (-1, 1):
        px_p, py_p = cx + sx * rad, ring_cy
        p = 36
        draw.polygon([(px_p, py_p - p), (px_p + p, py_p), (px_p, py_p + p), (px_p - p, py_p)], fill=pip_col)

    # 3. Clean Flat 2D VLC Traffic Cone with smooth rounded crown tip & generous headroom
    tip_r = 76.0
    tip_arc_cy = 296.0 + tip_r  # Apex cleanly at y=296 (~14.5% headroom)
    base_y = 1612.0
    base_half_w = 562.0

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
    cone_poly = arc_pts + [(cx + base_half_w, base_y), (cx - base_half_w, base_y)]
    cone_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(cone_mask).polygon(cone_poly, fill=255)

    # Rich vibrant VLC orange flat vertical tone (deep enough so luminous ivory-white rune pops)
    cone_layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    cld = ImageDraw.Draw(cone_layer, "RGBA")
    o_top, o_bot = (248, 112, 0), (222, 78, 0)
    for y in range(290, int(base_y) + 2):
        t = max(0.0, min(1.0, (y - 296.0) / (base_y - 296.0)))
        col = tuple(int(o_top[i] + (o_bot[i] - o_top[i]) * t) for i in range(3)) + (255,)
        cld.line([(0, y), (S, y)], fill=col)

    # Single bold crisp white VLC reflective collar stripe right above the base (clear of the rune)
    cld.rectangle([0, 1430, S, 1528], fill=(255, 255, 255, 248))

    cone_layer.putalpha(cone_mask)
    bg = Image.alpha_composite(bg, cone_layer)
    draw = ImageDraw.Draw(bg, "RGBA")

    # Clean flat rounded base bar
    bar_w, bar_h = 1326, 112
    bx0, bx1 = cx - bar_w / 2.0, cx + bar_w / 2.0
    by0, by1 = base_y - 4.0, base_y - 4.0 + bar_h
    if variant == "dark":
        draw.rounded_rectangle([bx0, by0, bx1, by1], radius=44, fill=(60, 66, 80, 255))
        draw.rounded_rectangle([bx0 + 16, by0, bx1 - 16, by0 + 18], radius=9, fill=(88, 96, 114, 255))
    else:
        draw.rounded_rectangle([bx0, by0 + 16, bx1, by1 + 6], radius=44, fill=(224, 96, 0, 255))
        draw.rounded_rectangle([bx0, by0, bx1, by1 - 12], radius=40, fill=(34, 38, 48, 255))

    # 4. Bold, ultra-clean luminous Nordic Bind-Rune (unmistakable at 32px, 48px, 64px, and 1024px)
    rune_cy = 1002.0
    rune_scale = 1.16
    stroke_w = 70.0  # ~2.2px solid stroke at 48px Dock scale

    # Subtle warm dark recessed drop-shadow for instant separation
    sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    draw_optimum_rune(ImageDraw.Draw(sh, "RGBA"), cx, rune_cy + 18, rune_scale, stroke_w + 16, (52, 16, 0, 130))
    sh = sh.filter(ImageFilter.GaussianBlur(18))
    sh.putalpha(ImageChops.multiply(sh.getchannel("A"), cone_mask))
    bg = Image.alpha_composite(bg, sh)

    # Soft luminous golden-white bloom on Dark mode
    if variant == "dark":
        gl = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        draw_optimum_rune(ImageDraw.Draw(gl, "RGBA"), cx, rune_cy, rune_scale, stroke_w + 30, (255, 232, 148, 105))
        gl = gl.filter(ImageFilter.GaussianBlur(26))
        bg = Image.alpha_composite(bg, gl)

    # Crisp luminous ivory-white rune foreground
    draw_optimum_rune(ImageDraw.Draw(bg, "RGBA"), cx, rune_cy, rune_scale, stroke_w, (255, 252, 240, 255))
    return bg


def build_macos_icon(variant: str) -> Image.Image:
    art = render_optimum_art(variant).resize((824, 824), Image.Resampling.LANCZOS)
    art_canvas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    art_canvas.paste(art, (100, 100))

    rim_color = (255, 255, 255, 44) if variant == "dark" else (0, 0, 0, 28)
    rim_layer = Image.new("RGBA", (1024, 1024), rim_color)
    rim_layer.putalpha(ImageChops.multiply(RIM_MASK, Image.new("L", (1024, 1024), rim_color[3])))
    art_canvas = Image.alpha_composite(art_canvas, rim_layer)
    art_canvas.putalpha(MASK_1024)

    out = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    shadow_opacity = 92 if variant == "dark" else 68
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
            os.path.join(PREVIEW_DIR, f"ansuz-flat-icon-{variant}-squircle.png"), "PNG", optimize=True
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
    print(f"Built optimum {variant}: {icns_path} ({os.path.getsize(icns_path)} bytes)")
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
        dock.save(os.path.join(PREVIEW_DIR, "ansuz-optimum-dock-final.png"), "PNG")
        print("Saved final optimum Dock preview!")


if __name__ == "__main__":
    main()

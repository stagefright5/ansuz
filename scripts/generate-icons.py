#!/usr/bin/env python3
"""Generate pure flat 2D Dark & Light Ansuz (ᚨ) × Play-Prism macOS app icons."""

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


def gradient_mask_fill(S: int, mask: Image.Image, y0: float, y1: float, top_rgb, bot_rgb) -> Image.Image:
    layer = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer, "RGBA")
    for y in range(max(0, int(y0) - 24), min(S, int(y1) + 24)):
        t = max(0.0, min(1.0, (y - y0) / max(1.0, y1 - y0)))
        col = tuple(int(top_rgb[i] + (bot_rgb[i] - top_rgb[i]) * t) for i in range(3)) + (255,)
        d.line([(0, y), (S, y)], fill=col)
    layer.putalpha(mask)
    return layer


def draw_chiseled_bar(draw: ImageDraw.ImageDraw, p0, p1, w: float, col, bevel0=True, bevel1=True):
    """Carved Elder Futhark rune stroke with crisp chiseled terminals."""
    x0, y0 = p0
    x1, y1 = p1
    dx, dy = x1 - x0, y1 - y0
    L = math.hypot(dx, dy)
    if L < 1e-6:
        return
    ux, uy = dx / L, dy / L
    nx, ny = -uy * (w * 0.5), ux * (w * 0.5)
    pts = []
    if bevel0:
        pts.append((x0 - ux * (w * 0.28), y0 - uy * (w * 0.28)))
    pts.append((x0 + nx, y0 + ny))
    pts.append((x1 + nx, y1 + ny))
    if bevel1:
        pts.append((x1 + ux * (w * 0.28), y1 + uy * (w * 0.28)))
    pts.append((x1 - nx, y1 - ny))
    pts.append((x0 - nx, y0 - ny))
    draw.polygon(pts, fill=col)


def render_ansuz_icon(variant: str) -> Image.Image:
    """
    2048x2048 supersampled pure Ansuz (ᚨ) macOS icon:
    A razor-sharp chiseled Elder Futhark Ansuz (ᚨ) rune cradling a radiant Forge-Amber
    Play prism (▶) whose upper slope is mathematically parallel to the twin Ansuz branches,
    framed by a minimalist arcane circle with a subtle amber acoustic resonance arc.
    """
    S = 2048
    cx = cy = S / 2.0

    # 1. Studio Obsidian / Nordic Alabaster radial tile
    if variant == "dark":
        c0, c1 = (30, 34, 44), (11, 12, 17)
    else:
        c0, c1 = (250, 251, 254), (216, 222, 236)
    g = Image.new("RGBA", (256, 256))
    gp = g.load()
    for y in range(256):
        for x in range(256):
            t = min(1.0, math.hypot((x - 128) / 144.0, (y - 112) / 144.0))
            t = t * t * (3 - 2 * t)
            gp[x, y] = tuple(int(c0[i] + (c1[i] - c0[i]) * t) for i in range(3)) + (255,)
    bg = g.resize((S, S), Image.Resampling.BICUBIC)

    # Warm ambient glow behind the rune & play prism
    aura_col = (255, 134, 18, 66) if variant == "dark" else (255, 126, 12, 24)
    aura = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    ImageDraw.Draw(aura, "RGBA").ellipse([cx - 580, cy - 580, cx + 580, cy + 580], fill=aura_col)
    bg = Image.alpha_composite(bg, aura.filter(ImageFilter.GaussianBlur(150)))

    # 2. Minimalist arcane halo circle + subtle acoustic soundwave arc on the right (Ansuz = voice & sound)
    d = ImageDraw.Draw(bg, "RGBA")
    rad = 742
    ring_col = (102, 112, 138, 126) if variant == "dark" else (142, 152, 176, 155)
    d.arc([cx - rad, cy - rad, cx + rad, cy + rad], start=30, end=330, fill=ring_col, width=20)
    wave_col = (255, 150, 32, 215) if variant == "dark" else (236, 98, 0, 210)
    d.arc([cx - rad, cy - rad, cx + rad, cy + rad], start=-24, end=24, fill=wave_col, width=24)

    # 3. Geometrically locked Elder Futhark ᚨ (Ansuz) + Parallel Play Prism (▶)
    # Optically centered horizontally: stave at cx - 260, branch & play tips aligned at sx + 600 = cx + 340
    sx = cx - 260.0
    stave_w = 178.0
    branch_w = 158.0
    slope = math.tan(math.radians(31.5))  # 0.6128 — crisp authentic ᚨ branch angle!
    branch_dx = 600.0
    branch_dy = branch_dx * slope

    rune_mask = Image.new("L", (S, S), 0)
    md = ImageDraw.Draw(rune_mask)
    # Main vertical chiseled stave (sharp spear top & bottom)
    md.polygon(
        [
            (sx, 286.0),
            (sx + stave_w * 0.5, 372.0),
            (sx + stave_w * 0.5, 1676.0),
            (sx, 1762.0),
            (sx - stave_w * 0.5, 1676.0),
            (sx - stave_w * 0.5, 372.0),
        ],
        fill=255,
    )
    # Upper Ansuz branch (parallel slope 31.5°)
    draw_chiseled_bar(md, (sx + 10.0, 418.0), (sx + branch_dx, 418.0 + branch_dy), branch_w, 255, bevel0=False, bevel1=True)
    # Lower Ansuz branch (exact parallel slope 31.5°)
    draw_chiseled_bar(md, (sx + 10.0, 845.0), (sx + branch_dx, 845.0 + branch_dy), branch_w, 255, bevel0=False, bevel1=True)

    # Radiant Forge-Amber Play Prism (▶) — top edge 100% parallel to the twin Ansuz branches,
    # right tip aligned vertically with the branch tips, bottom vertex aligned with stave shoulder!
    px0 = sx + 148.0
    px1 = sx + branch_dx
    pdx = px1 - px0
    p_top_y = 1114.0
    p_mid_y = p_top_y + pdx * slope
    p_bot_y = p_mid_y + pdx * slope
    play_mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(play_mask).polygon([(px0, p_top_y), (px1, p_mid_y), (px0, p_bot_y)], fill=255)

    # 4. Crisp flat-studio shading & luminous amber bloom
    if variant == "dark":
        gl_p = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        gl_p.paste((255, 148, 20, 165), (0, 0), play_mask)
        bg = Image.alpha_composite(bg, gl_p.filter(ImageFilter.GaussianBlur(50)))
        gl_r = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        gl_r.paste((220, 230, 255, 42), (0, 0), rune_mask)
        bg = Image.alpha_composite(bg, gl_r.filter(ImageFilter.GaussianBlur(30)))
        rune_layer = gradient_mask_fill(S, rune_mask, 286.0, 1762.0, (255, 253, 246), (204, 212, 232))
        play_layer = gradient_mask_fill(S, play_mask, p_top_y, p_bot_y, (255, 200, 68), (238, 92, 0))
    else:
        combined_mask = ImageChops.lighter(rune_mask, play_mask)
        sh = Image.new("RGBA", (S, S), (0, 0, 0, 0))
        sh.paste((20, 26, 42, 56), (0, 22), combined_mask)
        bg = Image.alpha_composite(bg, sh.filter(ImageFilter.GaussianBlur(26)))
        rune_layer = gradient_mask_fill(S, rune_mask, 286.0, 1762.0, (38, 44, 58), (18, 22, 32))
        play_layer = gradient_mask_fill(S, play_mask, p_top_y, p_bot_y, (255, 136, 0), (222, 74, 0))

    bg = Image.alpha_composite(bg, rune_layer)
    bg = Image.alpha_composite(bg, play_layer)
    return bg


def build_macos_icon(variant: str) -> Image.Image:
    art = render_ansuz_icon(variant).resize((824, 824), Image.Resampling.LANCZOS)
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
            os.path.join(PREVIEW_DIR, f"ansuz-pure-{variant}-squircle.png"), "PNG", optimize=True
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
    print(f"Built pure Ansuz {variant}: {icns_path} ({os.path.getsize(icns_path)} bytes)")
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
        dock.save(os.path.join(PREVIEW_DIR, "ansuz-pure-dock-final.png"), "PNG")
        print("Saved pure Ansuz Dock preview!")


if __name__ == "__main__":
    main()

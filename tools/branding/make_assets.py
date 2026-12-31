#!/usr/bin/env python3
"""Build every RustyDesk brand asset from branding/logo.jpg.

Outputs:
  crates/rf-app/assets/rustydesk.{png,ico,svg}
  crates/rf-app/assets/rustydesk-small.svg
  crates/rf-app/assets/rustydesk-wordmark.svg
  crates/rf-app/assets/splash.{gif,webp}
  packaging/msix/Assets/*.png
  docs/assets/rustydesk-{logo,banner}.png
"""
from __future__ import annotations

import base64
import io
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "branding" / "logo.jpg"
ASSETS = ROOT / "crates" / "rf-app" / "assets"
MSIX = ROOT / "packaging" / "msix" / "Assets"
DOCS = ROOT / "docs" / "assets"

BG = (247, 247, 249)
INK = (27, 26, 31)
ORANGE = (255, 122, 47)

CROP = (120, 120, 632, 632)  # 512px square around the folder and cards


def rounded_mask(size: int, radius: int) -> Image.Image:
    m = Image.new("L", (size, size), 0)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    return m


def master_tile() -> Image.Image:
    """512x512 light tile with the folder logo, rounded transparent corners."""
    src = Image.open(SOURCE).convert("RGB").crop(CROP).resize((512, 512), Image.LANCZOS)
    tile = src.convert("RGBA")
    tile.putalpha(rounded_mask(512, 112))
    return tile


def master_art() -> Image.Image:
    """512x512 crop without the tile mask (for Windows unplated icons)."""
    src = Image.open(SOURCE).convert("RGB").crop((150, 190, 602, 602)).resize((512, 512), Image.LANCZOS)
    return src.convert("RGBA")


def save_png(img: Image.Image, path: Path, size: int | None = None):
    path.parent.mkdir(parents=True, exist_ok=True)
    out = img if size is None else img.resize((size, size), Image.LANCZOS)
    out.save(path, "PNG", optimize=True)


def data_uri(img: Image.Image, size: int) -> str:
    buf = io.BytesIO()
    img.resize((size, size), Image.LANCZOS).save(buf, "PNG", optimize=True)
    return "data:image/png;base64," + base64.b64encode(buf.getvalue()).decode("ascii")


def svg_wrap(uri: str, size: int = 256, radius: float = 0) -> str:
    rx = f' rx="{radius}"' if radius else ""
    return (
        f'<!-- RustyDesk mark, generated from branding/logo.jpg by tools/branding/make_assets.py -->\n'
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" width="{size}" height="{size}">\n'
        f'  <image x="0" y="0" width="{size}" height="{size}" href="{uri}"{rx}/>\n'
        f'</svg>\n'
    )


def text_advance(text: str, font_size: int, spacing: float = 0.0) -> float:
    from fontTools.ttLib import TTFont

    font = TTFont(str(Path("C:/Windows/Fonts") / "segoeuib.ttf"))
    upem = font["head"].unitsPerEm
    cmap = font.getBestCmap()
    glyphs = font.getGlyphSet()
    scale = font_size / upem
    return sum(glyphs[cmap[ord(ch)]].width * scale + spacing for ch in text if ord(ch) in cmap)


def outline_text(text: str, font_size: int, x0: float, baseline: float, fill: str, spacing: float = 0.0) -> str:
    """Text as SVG glyph outlines, so the wordmark needs no fonts and recolours cleanly."""
    from fontTools.pens.svgPathPen import SVGPathPen
    from fontTools.pens.transformPen import TransformPen
    from fontTools.ttLib import TTFont

    font_path = Path("C:/Windows/Fonts") / "segoeuib.ttf"
    font = TTFont(str(font_path))
    upem = font["head"].unitsPerEm
    cmap = font.getBestCmap()
    glyphs = font.getGlyphSet()
    scale = font_size / upem
    x = x0
    parts = []
    for ch in text:
        name = cmap.get(ord(ch))
        if not name:
            continue
        pen = SVGPathPen(glyphs)
        glyphs[name].draw(TransformPen(pen, (scale, 0, 0, -scale, x, baseline)))
        d = pen.getCommands()
        if d:
            parts.append(f'<path fill="{fill}" d="{d}"/>')
        x += glyphs[name].width * scale + spacing
    return "\n  ".join(parts)


def wordmark_svg(tile: Image.Image) -> str:
    uri = data_uri(tile, 256)
    rust = outline_text("Rusty", 164, 322, 238, "#f2f0ec", -3)
    desk = outline_text("Desk", 164, 322 + text_advance("Rusty", 164, -3), 238, "#ff7a2f", -3)
    return f'''<!-- RustyDesk wordmark, generated from branding/logo.jpg by tools/branding/make_assets.py -->
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1400 360" width="1400" height="360">
  <image x="18" y="48" width="264" height="264" href="{uri}"/>
  {rust}
  {desk}
</svg>
'''


def font(size: int, bold: bool = True):
    for name in (("segoeuib.ttf", "arialbd.ttf") if bold else ("segoeui.ttf", "arial.ttf")):
        try:
            return ImageFont.truetype(str(Path("C:/Windows/Fonts") / name), size)
        except OSError:
            continue
    return ImageFont.load_default()


def make_splash(tile: Image.Image):
    frames = []
    W, H = 640, 360
    for i in range(16):
        t = i / 15
        pulse = 0.5 - 0.5 * abs(2 * t - 1)  # 0..1..0
        im = Image.new("RGB", (W, H), BG)
        d = ImageDraw.Draw(im)
        # soft ambient glow in the brand orange
        glow = Image.new("RGB", (W, H), BG)
        gd = ImageDraw.Draw(glow)
        r = int(120 + 40 * pulse)
        gd.ellipse((W // 2 - r, H // 2 - r - 20, W // 2 + r, H // 2 + r - 20), fill=(255, 214, 190))
        glow = glow.filter(ImageFilter.GaussianBlur(55))
        im = Image.blend(im, glow, 0.55)
        d = ImageDraw.Draw(im)
        logo = tile.resize((150, 150), Image.LANCZOS)
        im.paste(logo, (74, 105), logo)
        d.text((252, 126), "Rusty", font=font(56), fill=INK)
        # draw "Desk" after measuring "Rusty"
        w = d.textlength("Rusty", font=font(56))
        d.text((252 + w, 126), "Desk", font=font(56), fill=ORANGE)
        d.text((256, 196), "Your files. Your desktop. Your rules.", font=font(18, bold=False), fill=(86, 84, 94))
        # progress bar
        x0, x1, y = 256, 566, 246
        d.rounded_rectangle((x0, y, x1, y + 7), radius=4, fill=(224, 222, 228))
        end = x0 + int((x1 - x0) * (0.12 + 0.82 * t))
        d.rounded_rectangle((x0, y, max(x0 + 8, end), y + 7), radius=4, fill=ORANGE)
        frames.append(im)
    frames[0].save(ASSETS / "splash.gif", save_all=True, append_images=frames[1:], duration=90, loop=0, optimize=True)
    frames[8].save(ASSETS / "splash.webp", "WEBP", quality=90)


def make_msix(tile: Image.Image, art: Image.Image):
    sizes = {
        "Square150x150Logo.png": 150,
        "Square44x44Logo.png": 44,
        "StoreLogo.png": 50,
    }
    for n in (16, 24, 32, 48, 256):
        sizes[f"Square44x44Logo.targetsize-{n}.png"] = n
    for name, size in sizes.items():
        save_png(tile, MSIX / name, size)
    for n in (16, 24, 32, 48, 256):
        save_png(art, MSIX / f"Square44x44Logo.targetsize-{n}_altform-unplated.png", n)
    # Wide tile
    W, H = 310, 150
    w = Image.new("RGBA", (W, H), (23, 23, 27, 255))
    d = ImageDraw.Draw(w)
    w.paste(tile.resize((112, 112), Image.LANCZOS), (20, 19), tile.resize((112, 112), Image.LANCZOS))
    d.text((142, 48), "Rusty", font=font(30), fill=(242, 240, 236))
    rw = d.textlength("Rusty", font=font(30))
    d.text((142 + rw, 48), "Desk", font=font(30), fill=ORANGE)
    d.text((143, 88), "File manager + desktop shell", font=font(12, bold=False), fill=(170, 168, 178))
    w.save(MSIX / "Wide310x150Logo.png", "PNG", optimize=True)


def make_docs(tile: Image.Image):
    save_png(tile, DOCS / "rustydesk-logo.png", 512)
    W, H = 1600, 420
    banner = Image.new("RGBA", (W, H), (18, 18, 22, 255))
    # ambient glow
    glow = Image.new("RGB", (W, H), (18, 18, 22))
    gd = ImageDraw.Draw(glow)
    gd.ellipse((60, 40, 520, 500), fill=(120, 62, 34))
    gd.ellipse((1100, -140, 1700, 360), fill=(58, 54, 74))
    glow = glow.filter(ImageFilter.GaussianBlur(90)).convert("RGBA")
    banner.alpha_composite(glow)
    banner.alpha_composite(tile.resize((252, 252), Image.LANCZOS), (96, 84))
    d = ImageDraw.Draw(banner)
    d.text((396, 108), "Rusty", font=font(110), fill=(242, 240, 236))
    rw = d.textlength("Rusty", font=font(110))
    d.text((396 + rw, 108), "Desk", font=font(110), fill=ORANGE)
    d.text((402, 256), "The fast Windows file manager, now a complete desktop shell.", font=font(28, bold=False), fill=(196, 193, 202))
    banner.convert("RGB").save(DOCS / "rustydesk-banner.png", "PNG", optimize=True)


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    tile = master_tile()
    art = master_art()

    save_png(tile, ASSETS / "rustydesk.png")
    ico_sizes = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]
    tile.save(ASSETS / "rustydesk.ico", format="ICO", sizes=ico_sizes)

    (ASSETS / "rustydesk.svg").write_text(svg_wrap(data_uri(tile, 256)), encoding="utf-8")
    (ASSETS / "rustydesk-small.svg").write_text(svg_wrap(data_uri(tile, 96)), encoding="utf-8")
    (ASSETS / "rustydesk-wordmark.svg").write_text(wordmark_svg(tile), encoding="utf-8")

    make_splash(tile)
    make_msix(tile, art)
    make_docs(tile)
    print("brand assets generated")


if __name__ == "__main__":
    main()

"""Render DesignWiz marks to web PNG, native RGBA, Windows ICO and macOS ICNS."""

import argparse
from html import escape
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from PIL import Image

MARKS = Path(__file__).resolve().parent
RASTER = 1024
ICO_STANDARD = (16, 24, 32, 48, 64, 128, 256)
RGBA_APPS = {"shellwiz", "filewiz", "keywiz", "apiwiz", "diskwiz", "exewiz"}
NATIVE_ASSETS = {
    "spacewiz": (128, (16, 20, 24, 32, 40, 48, 64, 128, 256)),
    "searchwiz": (1024, ICO_STANDARD),
    "zipwiz": (256, ICO_STANDARD),
    "termwiz": (256, ICO_STANDARD),
    "contextwiz": (256, ICO_STANDARD),
    "notewiz": (256, ICO_STANDARD),
}

def validate_png(path, size):
    with Image.open(path) as decoded:
        assert decoded.format == "PNG" and decoded.mode == "RGBA"
        assert decoded.size == (size, size)
        assert decoded.getpixel((0, 0))[3] == 0
        assert decoded.getchannel("A").getextrema() == (0, 255)


def save_ico(image, path, sizes):
    dimensions = [(size, size) for size in sizes]
    image.save(path, sizes=dimensions)
    with Image.open(path) as decoded:
        assert decoded.ico.sizes() == set(dimensions)
        for size in dimensions:
            frame = decoded.ico.getimage(size)
            assert frame.size == size and frame.mode == "RGBA"
            assert frame.getpixel((0, 0))[3] <= 4  # A few levels of Lanczos ringing at 16px.


def save_exports(stem, image, output):
    web = output / "png" / f"{stem}.png"
    web.parent.mkdir(exist_ok=True, parents=True)
    image.resize((128, 128), Image.Resampling.LANCZOS).save(web, optimize=True)
    validate_png(web, 128)

    ico = output / "ico" / f"{stem}.ico"
    ico.parent.mkdir(exist_ok=True, parents=True)
    save_ico(image, ico, ICO_STANDARD)

    native = output / "native"
    native.mkdir(exist_ok=True, parents=True)
    if stem in RGBA_APPS:
        pixels = image.resize((64, 64), Image.Resampling.LANCZOS).tobytes()
        assert len(pixels) == 64 * 64 * 4
        (native / f"{stem}.rgba").write_bytes(pixels)

    if stem in NATIVE_ASSETS:
        png_size, icon_sizes = NATIVE_ASSETS[stem]
        png = native / f"{stem}.png"
        ico = native / f"{stem}.ico"
        icns = native / f"{stem}.icns"
        image.resize((png_size, png_size), Image.Resampling.LANCZOS).save(png, optimize=True)
        validate_png(png, png_size)
        save_ico(image, ico, icon_sizes)
        image.save(icns)
        with Image.open(icns) as decoded:
            assert decoded.size == (RASTER, RASTER) and len(decoded.info["sizes"]) == 8
            decoded.load()
            assert decoded.mode == "RGBA" and decoded.getpixel((0, 0))[3] == 0


def rasterize(browser, sources=None):
    """Yield the SVG stems and their 1024-pixel straight RGBA images."""
    marks = list(sources) if sources else sorted(MARKS.glob("*.svg"))
    assert marks, "Select at least one mark"
    with TemporaryDirectory(prefix="wiz-marks-") as directory:
        root = Path(directory)
        # Render each icon at the same origin so batch and targeted exports match.
        for mark in marks:
            html = root / f"{mark.stem}.html"
            png = root / f"{mark.stem}.png"
            src = escape(mark.resolve().as_uri())
            html.write_text(
                '<!doctype html><meta charset="utf-8"><style>'
                'body { margin: 0; } img { display: block; }'
                f'</style><img src="{src}" alt="" width="{RASTER}" height="{RASTER}">',
                encoding="utf-8",
            )
            result = subprocess.run(
                [str(browser), "--headless=new", "--no-first-run", "--disable-background-networking",
                 "--disable-gpu", "--force-device-scale-factor=1", "--hide-scrollbars",
                 "--default-background-color=00000000", f"--window-size={RASTER},{RASTER}",
                 f"--user-data-dir={root / 'browser'}", f"--screenshot={png}", html.as_uri()],
                timeout=60, capture_output=True, check=True,
            )
            if not png.exists():
                raise RuntimeError(result.stderr.decode(errors="replace"))
            with Image.open(png) as rendered:
                assert rendered.mode == "RGBA" and rendered.size == (RASTER, RASTER)
                yield mark.stem, rendered.copy()


def render(browser, output, sources=None):
    count = 0
    for stem, image in rasterize(browser, sources):
        save_exports(stem, image, output)
        count += 1
    return count


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser", required=True, type=Path, help="Chromium or Chrome executable")
    parser.add_argument("--out", required=True, type=Path, help="Output directory")
    parser.add_argument("sources", nargs="*", type=Path, help="SVG files, defaults to all marks")
    args = parser.parse_args()
    print(f"Rendered and verified {render(args.browser, args.out, args.sources)} product marks.")

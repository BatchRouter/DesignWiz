"""Build or verify the standalone Wiz Sunset icon ZIP."""

import argparse
import json
from pathlib import Path
import re
import struct
import subprocess
import tempfile
import zipfile
import zlib


ICONS = Path(__file__).resolve().parent
ROOT = ICONS.parent
FRAME_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
ZIP_TIMESTAMP = (1980, 1, 1, 0, 0, 0)
ZIP_PERMISSIONS = 0o100644 << 16
ICON_HEADER = struct.Struct("<HHH")
ICON_ENTRY = struct.Struct("<BBBBHHII")
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
WINDOWS_GUIDE = b"""Wiz Sunset icons for Windows

Extract the ZIP to a folder you want to keep. Open ico/ for Windows icons.
The same designs are available in svg/ as editable vector artwork.
Find icon names and categories in catalog.json.

Shortcut: Right-click a desktop shortcut, choose Properties, and select
Change Icon on the Shortcut tab. Click Browse and choose an .ico file.
Click OK and Apply.

Folder: Right-click a folder, choose Properties, and select Change Icon on
the Customize tab. Click Browse and choose an .ico file. Click OK and Apply.

Keep the selected .ico files at the path you used. If you move them, choose
the icons again from their new location.

See LICENSE and NOTICE for licensing and attribution.
"""


def check(condition, message):
    if not condition:
        raise ValueError(message)


def source_bytes(path):
    return path.read_bytes().replace(b"\r\n", b"\n")


def source_files():
    catalog = source_bytes(ICONS / "catalog.json")
    ids = [item["id"] for item in json.loads(catalog)]
    check(ids and len(ids) == len(set(ids)), "Missing or duplicate catalog IDs")
    check(all(re.fullmatch(r"[a-z][a-z0-9-]*", id) for id in ids), "Invalid catalog ID")
    expected_art = {f"{id}.svg" for id in ids}
    check(
        expected_art == {path.name for path in (ICONS / "svg").glob("*.svg")},
        "Catalog does not match icons/svg",
    )
    files = {
        "catalog.json": catalog,
        "LICENSE": source_bytes(ROOT / "LICENSE"),
        "NOTICE": source_bytes(ROOT / "NOTICE"),
        "README.txt": WINDOWS_GUIDE,
    }
    files.update({f"svg/{name}": source_bytes(ICONS / "svg" / name) for name in expected_art})
    return ids, files


def verify_png(png, size, label):
    check(png.startswith(PNG_SIGNATURE), f"Invalid PNG signature in {label}")
    pos = len(PNG_SIGNATURE)
    compressed = []
    while True:
        check(pos + 12 <= len(png), f"Missing or incomplete PNG chunk in {label}")
        length, kind = struct.unpack_from(">I4s", png, pos)
        end = pos + 8 + length
        check(end + 4 <= len(png), f"Truncated PNG chunk in {label}")
        payload = png[pos + 8 : end]
        (crc,) = struct.unpack_from(">I", png, end)
        check(zlib.crc32(kind + payload) == crc, f"Bad PNG chunk CRC in {label}")
        if pos == len(PNG_SIGNATURE):
            expected = struct.pack(">II5B", size, size, 8, 6, 0, 0, 0)
            check(kind == b"IHDR" and payload == expected, f"Invalid PNG header in {label}")
        elif kind == b"IDAT":
            compressed.append(payload)
        elif kind == b"IEND":
            check(length == 0 and end + 4 == len(png), f"Invalid PNG end in {label}")
            break
        else:
            raise ValueError(f"Unexpected PNG chunk {kind!r} in {label}")
        pos = end + 4

    stride = 1 + 4 * size  # Every RGBA scanline starts with a filter byte.
    decoder = zlib.decompressobj()
    try:
        pixels = decoder.decompress(b"".join(compressed), stride * size + 1)
    except zlib.error as error:
        raise ValueError(f"Invalid compressed PNG data in {label}") from error
    check(
        decoder.eof and not decoder.unused_data and len(pixels) == stride * size,
        f"Invalid PNG pixel data in {label}",
    )
    check(max(pixels[::stride]) <= 4, f"Invalid PNG filter in {label}")


def verify_ico(data, name):
    directory_end = ICON_HEADER.size + ICON_ENTRY.size * len(FRAME_SIZES)
    check(len(data) >= directory_end, f"Incomplete ICO directory in {name}")
    check(ICON_HEADER.unpack_from(data) == (0, 1, len(FRAME_SIZES)), f"Invalid ICO header in {name}")
    next_offset = directory_end
    for index, size in enumerate(FRAME_SIZES):
        label = f"{name} ({size} px)"
        entry = ICON_ENTRY.unpack_from(data, ICON_HEADER.size + index * ICON_ENTRY.size)
        dimension = size % 256
        check(entry[:6] == (dimension, dimension, 0, 0, 1, 32), f"Invalid ICO entry in {label}")
        length, offset = entry[6:]
        check(offset == next_offset and offset + length <= len(data), f"Invalid ICO range in {label}")
        next_offset = offset + length
        verify_png(data[offset:next_offset], size, label)
    check(next_offset == len(data), f"Unexpected trailing ICO data in {name}")


def verify_zip(path, ids, files):
    ico_names = [f"ico/{id}.ico" for id in ids]
    with zipfile.ZipFile(path) as archive:
        check(archive.namelist() == sorted([*files, *ico_names]), "Unexpected ZIP entries or order")
        check(archive.testzip() is None, "A ZIP entry failed its CRC check")
        for info in archive.infolist():
            check(
                (info.date_time, info.create_system, info.external_attr, info.compress_type)
                == (ZIP_TIMESTAMP, 3, ZIP_PERMISSIONS, zipfile.ZIP_STORED),
                f"Unexpected ZIP metadata for {info.filename}",
            )
        for name, data in files.items():
            check(archive.read(name) == data, f"ZIP entry differs from source: {name}")
        for name in ico_names:
            verify_ico(archive.read(name), name)


def build_zip(output, ids, files):
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="wiz-sunset-", dir=output.parent) as folder:
        staging = Path(folder)
        ico_dir = staging / "ico"
        subprocess.run(
            [
                "cargo", "run", "--locked", "--release", "--manifest-path", str(ICONS / "Cargo.toml"),
                "--features", "raster", "--example", "export", "--", str(ico_dir),
            ],
            cwd=ROOT,
            check=True,
        )
        ico_names = {f"{id}.ico" for id in ids}
        check({path.name for path in ico_dir.iterdir()} == ico_names, "ICO export differs from catalog")
        entries = {**files, **{f"ico/{name}": (ico_dir / name).read_bytes() for name in ico_names}}
        staged_zip = staging / output.name
        with zipfile.ZipFile(staged_zip, mode="w") as archive:
            for name in sorted(entries):
                entry = zipfile.ZipInfo(name, date_time=ZIP_TIMESTAMP)
                entry.create_system = 3  # Store the same Unix permissions on every host.
                entry.external_attr = ZIP_PERMISSIONS
                archive.writestr(entry, entries[name])
        verify_zip(staged_zip, ids, files)
        staged_zip.replace(output)


def main():
    version = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))["version"]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "dist" / f"Wiz-Sunset-{version}.zip")
    parser.add_argument("--verify", action="store_true", help="Verify an existing ZIP without Cargo")
    args = parser.parse_args()
    output = args.output.resolve()
    ids, files = source_files()
    if args.verify:
        verify_zip(output, ids, files)
        print(f"Verified {output} ({len(ids)} icons, {len(FRAME_SIZES)} frames each)")
    else:
        build_zip(output, ids, files)
        print(f"Built {output} ({len(ids)} icons, {len(FRAME_SIZES)} frames each)")


if __name__ == "__main__":
    main()

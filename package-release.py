"""Build the portable gallery and verify the two public DesignWiz release artifacts."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import tarfile
import zipfile


ROOT = Path(__file__).resolve().parent
RELEASE = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))
VERSION = RELEASE["version"]
GALLERY_NAME = f"DesignWiz-gallery-{VERSION}.zip"
PACKAGE_NAME = f"batchrouter-designwiz-{VERSION}.tgz"
MARKS = [path.relative_to(ROOT).as_posix() for path in sorted((ROOT / "marks").glob("*.svg"))]
SUNSET_CATALOGS = ["icons/catalog.json", "icons/catalog.js"]
SUNSET_ICONS = [path.relative_to(ROOT).as_posix() for path in sorted((ROOT / "icons/svg").glob("*.svg"))]
OFFLINE = [
    "LICENSE",
    "NOTICE",
    "demo.css",
    "demo.js",
    "designwiz.css",
    "fonts/Inter-LICENSE.txt",
    "fonts/SOURCE.md",
    "fonts/wiz-inter.ttf",
    "index.html",
    *MARKS,
    *SUNSET_CATALOGS,
    *SUNSET_ICONS,
]
PACKAGE = [
    "LICENSE", "NOTICE", "README.md", "designwiz.css", "package.json",
    *MARKS, *SUNSET_CATALOGS, *SUNSET_ICONS,
]


def check(condition, message):
    if not condition:
        raise ValueError(message)


def gallery_bytes(name):
    path = ROOT / name
    # Match the Git source representation even on checkouts with CRLF conversion.
    data = path.read_bytes()
    if name != "fonts/wiz-inter.ttf":
        data = data.replace(b"\r\n", b"\n")
    if name == "index.html":
        # The web gallery links to the hosted manual. Keep the offline copy
        # independent of network navigation and validate every remaining URL.
        data, count = re.subn(
            rb'<nav aria-label="Documentation"><a href="https://batchrouter\.github\.io/DocWiz/designwiz/" data-wiz-docs>.*?</a></nav>',
            b"", data, flags=re.DOTALL,
        )
        check(count == 1, "Expected exactly one hosted DocWiz link")
    return data


def build_gallery(output):
    with zipfile.ZipFile(output, mode="w") as archive:
        for name in sorted(OFFLINE):
            # Stored entries, a fixed timestamp and Unix 0644 files are independent
            # of the local platform, zlib version, permissions and checkout date.
            entry = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            archive.writestr(entry, gallery_bytes(name))


def verify_gallery(path):
    with zipfile.ZipFile(path) as archive:
        check(archive.namelist() == sorted(OFFLINE), "Unexpected offline gallery entries")
        check(archive.testzip() is None, "A ZIP entry failed its CRC check")
        for name in OFFLINE:
            check(archive.read(name) == gallery_bytes(name), f"ZIP entry differs from source: {name}")
        markup = archive.read("index.html").decode("utf-8")
        local_assets = set(re.findall(r'(?:src|href)="([^"#]+)"', markup))
        check(local_assets <= set(OFFLINE), f"Unavailable offline assets: {local_assets - set(OFFLINE)}")
        for name in ("index.html", "demo.css", "demo.js", "designwiz.css", "icons/catalog.js"):
            content = archive.read(name).lower()
            for tracker in (b"analytics", b"googletagmanager", b"data-measurement-id"):
                check(tracker not in content, f"Unexpected analytics reference in {name}")
        font = archive.read("fonts/wiz-inter.ttf")
        expected = json.loads((ROOT / "tokens.json").read_text(encoding="utf-8"))["fontSha256"]
        check(hashlib.sha256(font).hexdigest() == expected, "Unexpected Inter font digest")


def verify_package(path):
    with tarfile.open(path, "r:gz") as archive:
        expected = [f"package/{name}" for name in PACKAGE]
        # Some npm versions automatically include a README from a matched subdirectory.
        for directory in ("marks", "icons"):
            readme = f"package/{directory}/README.md"
            if readme in archive.getnames():
                expected.append(readme)
        check(sorted(archive.getnames()) == sorted(expected),
              "Unexpected npm package entries")
        for item in archive:
            check(item.isfile(), f"Unexpected npm entry type: {item.name}")
            name = item.name.removeprefix("package/")
            data = archive.extractfile(item).read()
            check(data == (ROOT / name).read_bytes(), f"npm entry differs from source: {name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--verify", action="store_true", help="Verify both artifacts and write SHA256SUMS")
    options = parser.parse_args()
    gallery = options.out / GALLERY_NAME
    package = options.out / PACKAGE_NAME
    check(len(MARKS) == 22, "Expected 22 product marks")
    catalog = json.loads((ROOT / "icons/catalog.json").read_text(encoding="utf-8"))
    check(SUNSET_ICONS and SUNSET_ICONS == sorted(f"icons/svg/{entry['id']}.svg" for entry in catalog),
          "Wiz Sunset SVGs do not match the catalog")
    if options.verify:
        verify_gallery(gallery)
        verify_package(package)
        receipt = "".join(
            f"{hashlib.sha256(file.read_bytes()).hexdigest()}  {file.name}\n"
            for file in (gallery, package)
        )
        (options.out / "SHA256SUMS").write_bytes(receipt.encode("ascii"))
        print(f"Verified the gallery and npm package with {len(MARKS)} marks and {len(SUNSET_ICONS)} Wiz Sunset icons in each")
    else:
        options.out.mkdir(parents=True, exist_ok=True)
        build_gallery(gallery)
        print(f"Built {gallery}")


if __name__ == "__main__":
    main()

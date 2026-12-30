#!/usr/bin/env python3
"""Build a Wiz website: the app's own pages plus the shared files, header and footer from here.

The app's checkout is only read. The result goes into a folder of its own, _site unless --out says
otherwise, which git ignores.

    python3 ../DesignWiz/website/apply.py
"""

import argparse
from html import escape
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import shutil
from string import Template
import subprocess
import sys
from urllib.parse import urljoin


WEBSITE = Path(__file__).resolve().parent
DESIGN = WEBSITE.parent
PAGES = "https://batchrouter.github.io"
GITHUB = "https://github.com/BatchRouter"
SUITE = f"{PAGES}/StartWiz/#downloads"
MEASUREMENT_ID = "G-6HKJ3SD5HG"
MISSING = Path("404.html")
# The first line of the .gitignore in an output folder. Only a folder that has it is emptied.
OWN_FOLDER = "# Written by DesignWiz website/apply.py"


def load_projects():
    return {entry["name"]: entry for entry in json.loads((WEBSITE / "projects.json").read_text(encoding="utf-8"))}


class Landmarks(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.ids = []
        self.main = []
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        if identifier := attrs.get("id"):
            self.ids.append(identifier)
        if tag == "main":
            self.main.append(attrs)


def markers(name):
    return f"<!-- wiz:{name} -->", f"<!-- /wiz:{name} -->"


def fill_block(source, name, content):
    start, end = markers(name)
    if source.count(start) != 1 or source.count(end) != 1:
        raise ValueError(f"expected exactly one {name} marker pair")
    pattern = rf"^([ \t]*){re.escape(start)}[ \t]*(\r?\n).*?^\1{re.escape(end)}[ \t]*(?=\r?$)"
    match = re.search(pattern, source, flags=re.MULTILINE | re.DOTALL)
    if match is None:
        raise ValueError(f"put the {name} markers on separate lines with matching indentation")
    indent, newline = match.groups()
    block = newline.join(indent + line for line in (start, *content.splitlines(), end))
    return source[:match.start()] + block + source[match.end():]


class HomeMetadata(HTMLParser):
    """Read the author's head and image descriptions, ignoring generated assets."""
    def __init__(self, source):
        super().__init__()
        self.meta = {}
        self.images = {}
        self.title = self.canonical = ""
        self.in_head = self.in_title = self.structured = False
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        if tag == "img" and attrs.get("src") and attrs.get("alt"):
            self.images[attrs["src"]] = attrs["alt"]
        if tag == "head":
            self.in_head = True
        if tag == "script" and (attrs.get("type") or "").lower() == "application/ld+json":
            self.structured = True
        if not self.in_head:
            return
        if tag == "title":
            self.in_title = True
        if tag == "link" and (attrs.get("rel") or "").lower() == "canonical":
            self.canonical = attrs.get("href")
        if tag == "meta":
            key = attrs.get("property") or attrs.get("name") or ""
            self.meta.setdefault(key.lower(), attrs.get("content") or "")

    def handle_data(self, data):
        if self.in_title:
            self.title += data

    def handle_endtag(self, tag):
        if tag == "head":
            self.in_head = False
        if tag == "title":
            self.in_title = False

    def defaults(self, name):
        home = f"{PAGES}/{name}/"
        meta = self.meta
        description = meta.get("description", "").strip()
        if (self.canonical != home or not self.title.strip() or not description
                or re.search(r"(?:^|[,\s])(noindex|none)(?:$|[,\s])", meta.get("robots", ""), re.I)):
            return
        image = meta.get("og:image", "")
        alt = meta.get("og:image:alt") or next(
            (text for src, text in self.images.items() if urljoin(home, src) == image), "")
        twitter_image = meta.get("twitter:image", image)
        fields = {
            "robots": "max-image-preview:large",
            "og:type": "website",
            "og:site_name": name,
            "og:title": self.title.strip(),
            "og:description": description,
            "og:url": home,
            "og:image:alt": alt,
            "twitter:card": "summary_large_image" if twitter_image else "summary",
            "twitter:title": meta.get("og:title", self.title.strip()),
            "twitter:description": meta.get("og:description", description),
            "twitter:image": image,
            "twitter:image:alt": alt if twitter_image == image else "",
        }
        for key, value in fields.items():
            if key not in meta and value:
                attr = "property" if key.startswith("og:") else "name"
                yield f'<meta {attr}="{key}" content="{escape(value)}">'
        if not self.structured:
            data = {"@context": "https://schema.org", "@type": "WebPage", "url": home,
                    "name": self.title.strip(), "description": description,
                    "publisher": {"@type": "Organization", "name": "BatchRouter", "url": "https://batchrouter.com"}}
            if image:
                data["image"] = image
            encoded = json.dumps(data, ensure_ascii=False).replace("<", r"\u003c")
            yield f'<script type="application/ld+json">{encoded}</script>'


def asset_links(source, prefix, newline, home_name=None):
    start, end = markers("assets")
    if start not in source and end not in source:
        head_end = re.search(r"^([ \t]*)</head>", source, flags=re.MULTILINE | re.IGNORECASE)
        if head_end is None:
            raise ValueError("expected </head> at the start of a line")
        indent = head_end[1] + "  "
        empty_block = f"{indent}{start}{newline}{indent}{end}{newline}"
        source = source[:head_end.start()] + empty_block + source[head_end.start():]
    defaults = ()
    if home_name:
        authored = fill_block(source, "assets", "")
        defaults = HomeMetadata(authored).defaults(home_name)
    return fill_block(source, "assets", "\n".join((
        *defaults,
        f'<link rel="stylesheet" href="{prefix}assets/wiz-shell.css">',
        f'<link rel="stylesheet" href="{prefix}assets/wiz-analytics.css">',
        f'<script defer src="{prefix}assets/wiz-copy.js"></script>',
        f'<script defer src="{prefix}assets/wiz-analytics.js" data-measurement-id="{MEASUREMENT_ID}"></script>',
    )))


def product_links(projects, current):
    links = []
    for name, project in projects.items():
        if not project.get("live", True):  # Nothing is published at its address yet.
            continue
        selected = ' aria-current="page"' if name == current else ""
        links.append(f'          <li><a href="{PAGES}/{name}/"{selected}>{name}</a></li>')
    return "\n".join(links)


def render_page(source, name, page, projects):
    """Fill the marked blocks of one page. `page` is its path inside the website."""
    project = projects[name]
    landmarks = Landmarks(source)
    if len(landmarks.main) != 1:
        raise ValueError("expected exactly one main landmark")
    main = landmarks.main[0]
    if not main.get("id") or main.get("tabindex") != "-1" or landmarks.ids.count(main["id"]) != 1:
        raise ValueError('give <main> a unique id and tabindex="-1" for the skip link')
    at_home = page == Path("index.html")
    if at_home and landmarks.ids.count(project["target"]) != 1:
        raise ValueError(f"expected a unique #{project['target']} navigation target")

    # GitHub shows 404.html at the address that was asked for, however deep that is.
    prefix = f"/{name}/" if page == MISSING else "../" * (len(page.parts) - 1) or "./"
    source_url = f"{GITHUB}/{name}"
    values = {
        "product_key": project.get("palette", name.lower()),
        "product_name": name,
        "home_href": prefix,
        "main_id": main["id"],
        "mark_href": f"{prefix}assets/{name.lower()}.svg",
        "suite_href": SUITE,
        "docs_href": f"{PAGES}/DocWiz/{name.lower()}/",
        "source_href": source_url,
        "action_href": f"{'' if at_home else prefix}#{project['target']}",
        "action_label": project["action"],
        "license_href": f"{source_url}/blob/main/{project.get('license', 'LICENSE')}",
        "sitemap_href": f"{prefix}sitemap.xml",
    }
    values = {key: escape(value, quote=True) for key, value in values.items()}
    values["product_links"] = product_links(projects, name if at_home else None)

    if page == MISSING:
        source = Template(source).safe_substitute(values)
    newline = "\r\n" if "\r\n" in source else "\n"
    for block in ("header", "footer"):
        template = Template((WEBSITE / f"{block}.html").read_text(encoding="utf-8"))
        source = fill_block(source, block, template.substitute(values))
    return asset_links(source, prefix, newline, name if at_home else None)


def shared_assets(name, project, app=None):
    """The files every page gets in assets/, as {file name: bytes}."""
    sources = {
        "wiz-shell.css": WEBSITE / "styles" / "wiz-shell.css",
        "wiz-copy.js": WEBSITE / "scripts" / "wiz-copy.js",
        "wiz-analytics.css": WEBSITE / "analytics" / "wiz-analytics.css",
        "wiz-analytics.js": WEBSITE / "analytics" / "wiz-analytics.js",
        "wiz-inter.woff2": WEBSITE / "fonts" / "wiz-inter.woff2",
        "Inter-LICENSE.txt": DESIGN / "fonts" / "Inter-LICENSE.txt",
        f"{name.lower()}.svg": (inside(app, project["app_mark"]) if "app_mark" in project
                                else DESIGN / "marks" / f"{name.lower()}.svg"),
    }
    if style := project.get("style"):
        sources["product.css"] = WEBSITE / "styles" / f"{style}.css"
    # A Windows checkout can hold CRLF, and the published text files must not depend on that.
    return {
        target: path.read_bytes() if path.suffix == ".woff2" else path.read_bytes().replace(b"\r\n", b"\n")
        for target, path in sources.items()
    }


def inside(root, relative):
    """A file of the app, named by a path that cannot leave its checkout."""
    path = (root / relative).resolve()
    if not path.is_relative_to(root.resolve()) or not path.is_file():
        raise ValueError(f"{relative} is not a file in {root}")
    return path


def prepare(out, source):
    """Make an empty output folder, and never empty one that something else made."""
    out, source = out.resolve(), source.resolve()
    if out.is_relative_to(source) or source.is_relative_to(out):
        raise ValueError(f"the output folder {out} and the website {source} must be apart")
    if out.exists() and any(out.iterdir()):
        ignore = out / ".gitignore"
        if not ignore.is_file() or not ignore.read_text(encoding="utf-8").startswith(OWN_FOLDER):
            raise ValueError(f"{out} has files that this script did not write; choose another --out")
        shutil.rmtree(out)
    out.mkdir(parents=True, exist_ok=True)


def apply(app, out, name, files=(), ignore_file=True):
    """Build the website of the checkout `app` into `out`. `files` are served from its main folder."""
    projects = load_projects()
    name = next((known for known in projects if known.lower() == name.lower()), name)
    project = projects.get(name, {})
    if "site" not in project:
        raise ValueError(f"{name} has no website in {WEBSITE / 'projects.json'}")
    site = app / project["site"]
    if not (site / "index.html").is_file():
        raise ValueError(f"missing {site / 'index.html'}")
    for path in (site, *site.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"a website cannot hold a link: {path}")
    extra = [inside(app, file) for file in files]

    assets = shared_assets(name, project, app)
    prepare(out, site)
    shutil.copytree(site, out, dirs_exist_ok=True)
    if ignore_file:  # First after copying, so a later run knows the folder even when this one fails.
        (out / ".gitignore").write_text(f"{OWN_FOLDER}\n*\n", encoding="utf-8", newline="\n")
    for path in extra:
        if (out / path.name).exists():
            raise ValueError(f"the website already has a {path.name}")
        shutil.copyfile(path, out / path.name)

    if not (out / MISSING).exists():
        shutil.copyfile(WEBSITE / MISSING, out / MISSING)
    shell = [marker for block in ("header", "footer", "assets") for marker in markers(block)]
    for path in sorted(out.rglob("*.html")):
        source = path.read_bytes().decode("utf-8")
        if not any(marker in source for marker in shell):
            continue
        page = path.relative_to(out)
        try:
            path.write_bytes(render_page(source, name, page, projects).encode("utf-8"))
        except ValueError as error:
            raise ValueError(f"{site / page}: {error}") from error

    (out / "assets").mkdir(exist_ok=True)
    for filename, data in assets.items():
        (out / "assets" / filename).write_bytes(data)
    return out


def repository_name(app):
    """The name in the origin address, else the folder's name."""
    try:
        url = subprocess.run(
            ["git", "-C", str(app), "remote", "get-url", "origin"],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        url = ""
    return re.split(r"[/:]", url.rstrip("/").removesuffix(".git"))[-1] or app.resolve().name


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("app", nargs="?", type=Path, default=Path("."), help="the app's checkout (default: here)")
    parser.add_argument("--out", type=Path, help="where the website goes (default: APP/_site)")
    parser.add_argument("--name", help="the project (default: from the git origin or the folder)")
    parser.add_argument("--file", action="append", default=[], dest="files", metavar="PATH",
                        help="a file of the app to serve from the main folder, such as install.sh")
    parser.add_argument("--no-ignore-file", action="store_true",
                        help="leave out the .gitignore in the output, for a folder that gets published")
    args = parser.parse_args(argv)
    out = apply(args.app, args.out or args.app / "_site", args.name or repository_name(args.app),
                args.files, ignore_file=not args.no_ignore_file)
    print(f"Built {out}. Open {out / 'index.html'} in a browser.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        sys.exit(str(error))

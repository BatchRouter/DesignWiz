import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import unittest

import apply


PAGE = """<!doctype html>
<html lang="en">
<head>
  <title>Product</title>
  <!-- wiz:assets -->
  <!-- /wiz:assets -->
</head>
<body>
  <!-- wiz:header -->
  <!-- /wiz:header -->
  <main id="content" tabindex="-1">
    <section id="install"><h1>Install</h1></section>
  </main>
  <!-- wiz:footer -->
  <!-- /wiz:footer -->
</body>
</html>
"""


HOME = PAGE.replace("<title>Product</title>", """<title>HashWiz &amp; files</title>
  <meta name="description" content="Compare &quot;files&quot; &amp; folders.">
  <link rel="canonical" href="https://batchrouter.github.io/HashWiz/">""")


class ApplyTest(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.app = Path(folder.name) / "HashWiz"
        self.out = self.app / "_site"
        self.write("docs/index.html", PAGE)

    def write(self, path, text):
        target = self.app / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="")
        return target

    def build(self, *files, name="HashWiz"):
        return apply.apply(self.app, self.out, name, files)

    def page(self, path="index.html"):
        return (self.out / path).read_bytes().decode("utf-8")

    def test_page_gets_header_footer_and_assets_and_the_checkout_stays(self):
        self.build()
        page = self.page()
        for expected in (
            'class="wiz-brand" href="./"',
            'href="#content">Skip to content</a>',
            'href="#install">Install</a>',
            'href="https://batchrouter.github.io/DocWiz/hashwiz/">Docs</a>',
            'href="https://batchrouter.github.io/HashWiz/" aria-current="page">HashWiz</a>',
            'href="./sitemap.xml">Sitemap</a>',
            '<link rel="stylesheet" href="./assets/wiz-shell.css">',
            'data-measurement-id="G-6HKJ3SD5HG"',
        ):
            self.assertIn(expected, page)
        self.assertEqual((self.app / "docs/index.html").read_text(encoding="utf-8"), PAGE)
        self.assertNotIn("<svg", page[page.index("<header"):page.index("</header>")])

    def test_filled_blocks_are_replaced_by_the_same_result(self):
        self.build()
        first = self.page()
        self.write("docs/index.html", first.replace("<span>HashWiz</span>", "<span>Old</span>"))
        self.build()
        self.assertEqual(self.page(), first)

    def test_missing_asset_markers_go_to_the_end_of_the_head(self):
        self.write("docs/index.html", PAGE.replace("  <!-- wiz:assets -->\n  <!-- /wiz:assets -->\n", ""))
        self.build()
        self.assertIn("<!-- /wiz:assets -->\n</head>", self.page())

    def test_share_metadata_uses_existing_card_and_accessible_description(self):
        source = HOME.replace("</head>", """  <meta property="og:title" content="Custom title">
  <meta property="og:image" content="https://batchrouter.github.io/HashWiz/assets/view.png">
</head>""").replace("</main>", '<img src="./assets/view.png" alt="Two files &amp; hashes"></main>')
        self.write("docs/index.html", source)
        self.build()
        page = self.page()
        self.assertEqual(page.count('property="og:title"'), 1)
        self.assertIn('name="twitter:title" content="Custom title"', page)
        self.assertIn('name="twitter:card" content="summary_large_image"', page)
        self.assertIn('name="twitter:image" content="https://batchrouter.github.io/HashWiz/assets/view.png"', page)
        for field in ("twitter:image:alt", "og:image:alt"):
            self.assertIn(f'"{field}" content="Two files &amp; hashes"', page)
        self.assertIn('property="og:description" content="Compare &quot;files&quot; &amp; folders."', page)
        self.write("docs/index.html", page)
        self.build()
        self.assertEqual(page, self.page())

    def test_structured_data_is_text_and_does_not_invent_an_image_or_product_details(self):
        self.write("docs/index.html", HOME.replace("folders.", "&lt;/script&gt;&lt;script&gt;"))
        self.build()
        page = self.page()
        data = json.loads(re.search(r'<script type="application/ld\+json">(.+?)</script>', page)[1])
        self.assertEqual(data["name"], "HashWiz & files")
        self.assertEqual(data["description"], 'Compare "files" & </script><script>')
        self.assertEqual(data["@type"], "WebPage")
        self.assertNotIn("image", data)
        self.assertNotIn('property="og:image', page)
        self.assertIn('name="twitter:card" content="summary"', page)

    def test_authored_metadata_and_different_image_descriptions_are_preserved(self):
        custom = """<meta name="robots" content="max-image-preview:none, follow">
  <meta property="og:image" content="https://batchrouter.github.io/HashWiz/first.png">
  <meta property="og:image:alt" content="First picture">
  <meta name="twitter:image" content="https://batchrouter.github.io/HashWiz/other.png">
  <script type="application/ld+json">{"@type":"SoftwareApplication"}</script>"""
        self.write("docs/index.html", HOME.replace("</head>", custom + "\n</head>"))
        self.build()
        page = self.page()
        self.assertIn(custom, page)
        self.assertEqual(page.count("application/ld+json"), 1)
        self.assertEqual(page.count('name="robots"'), 1)
        self.assertIn('property="og:site_name" content="HashWiz"', page)
        self.assertNotIn("twitter:image:alt", page)

    def test_no_defaults_for_excluded_or_non_home_pages(self):
        for content in ('<meta name="robots" content="noindex,follow">', '<meta name="robots" content="NONE">'):
            self.write("docs/index.html", HOME.replace("</head>", content + "\n</head>"))
            self.write("docs/other.html", HOME)
            self.build()
            for path in ("index.html", "other.html", "404.html"):
                self.assertNotIn("application/ld+json", self.page(path))
                self.assertNotIn("twitter:", self.page(path))

    def test_nested_page_points_back_and_keeps_its_line_endings(self):
        self.write("docs/guide/page.html", PAGE.replace("\n", "\r\n"))
        self.build()
        page = self.page("guide/page.html")
        self.assertIn('href="../#install"', page)
        self.assertIn('href="../assets/wiz-shell.css"', page)
        self.assertNotIn('aria-current="page"', page)
        self.assertNotIn("\n", page.replace("\r\n", ""))

    def test_missing_page_works_at_any_depth_and_an_app_can_bring_its_own(self):
        self.build()
        page = self.page("404.html")
        self.assertIn("<title>Page not found | HashWiz</title>", page)
        self.assertIn('href="/HashWiz/assets/wiz-shell.css"', page)
        self.assertIn('class="wiz-brand" href="/HashWiz/"', page)
        self.assertNotIn("$", page)
        self.write("docs/404.html", "own")
        self.build()
        self.assertEqual(self.page("404.html"), "own")

    def test_page_without_markers_is_published_byte_for_byte(self):
        self.write("docs/evidence.html", "<p>raw\r\n")
        self.build()
        self.assertEqual((self.out / "evidence.html").read_bytes(), b"<p>raw\r\n")

    def test_shared_files_replace_old_copies(self):
        self.write("docs/assets/wiz-shell.css", "old")
        self.write("docs/assets/app.png", "app")
        self.build()
        assets = self.out / "assets"
        self.assertEqual(
            sorted(path.name for path in assets.iterdir()),
            ["Inter-LICENSE.txt", "app.png", "hashwiz.svg", "product.css", "wiz-analytics.css",
             "wiz-analytics.js", "wiz-copy.js", "wiz-inter.woff2", "wiz-shell.css"],
        )
        self.assertNotEqual((assets / "wiz-shell.css").read_text(encoding="utf-8"), "old")
        self.assertNotIn(b"\r\n", (assets / "product.css").read_bytes())

    def test_named_files_are_served_from_the_main_folder(self):
        self.write("scripts/install.sh", "echo hi\n")
        self.build("scripts/install.sh")
        self.assertEqual((self.out / "install.sh").read_text(encoding="utf-8"), "echo hi\n")

    def test_named_files_cannot_leave_the_checkout_or_replace_a_page(self):
        self.write("../secret.txt", "no")
        self.write("index.html", "other")
        for path in ("../secret.txt", "index.html", "absent.sh"):
            with self.assertRaises(ValueError, msg=path):
                self.build(path)

    def test_output_is_ignored_by_git_and_rebuilt_without_leftovers(self):
        self.write("docs/old.txt", "old")
        self.build()
        (self.app / "docs/old.txt").unlink()
        self.build()
        self.assertFalse((self.out / "old.txt").exists())
        subprocess.run(["git", "init", "-q"], cwd=self.app, check=True)
        status = subprocess.run(["git", "status", "--porcelain", "--untracked-files=all"],
                                cwd=self.app, capture_output=True, text=True, check=True).stdout
        self.assertNotIn("_site", status)

    def test_never_empties_a_folder_it_did_not_make(self):
        keep = self.write("elsewhere/keep.txt", "keep")
        for out in (keep.parent, self.app, self.app / "docs", self.app / "docs/_site"):
            with self.assertRaises(ValueError, msg=out):
                apply.apply(self.app, out, "HashWiz")
        self.assertTrue(keep.is_file())

    def test_page_mistakes_are_reported(self):
        for wrong in (
            PAGE.replace('id="install"', 'id="other"'),
            PAGE.replace(' tabindex="-1"', ""),
            PAGE.replace("<!-- /wiz:footer -->", ""),
        ):
            self.write("docs/index.html", wrong)
            with self.assertRaises(ValueError):
                self.build()

    def test_unknown_project_is_refused(self):
        for name in ("Other", "DesignWiz"):
            with self.assertRaisesRegex(ValueError, "has no website"):
                self.build(name=name)

    def test_name_comes_from_the_origin_and_falls_back_to_the_folder(self):
        self.assertEqual(apply.repository_name(self.app), "HashWiz")
        subprocess.run(["git", "init", "-q"], cwd=self.app, check=True)
        subprocess.run(["git", "remote", "add", "origin", "https://github.com/BatchRouter/SortWiz.git"],
                       cwd=self.app, check=True)
        self.assertEqual(apply.repository_name(self.app), "SortWiz")

    def test_every_listed_project_has_its_files(self):
        projects = apply.load_projects()
        for name, project in projects.items():
            if "site" in project:
                self.assertTrue({"action", "target"} <= set(project), name)
                if "app_mark" in project:
                    self.write(project["app_mark"], "<svg/>")
                for data in apply.shared_assets(name, project, self.app).values():
                    self.assertTrue(data, name)

    def test_mailwiz_uses_its_own_mark_and_the_shell_palette(self):
        self.write("site/index.html", PAGE)
        with self.assertRaisesRegex(ValueError, "mailwiz.svg"):
            self.build(name="MailWiz")
        self.write("assets/mailwiz.svg", "<svg/>")
        self.build(name="MailWiz")
        self.assertEqual((self.out / "assets/mailwiz.svg").read_bytes(), b"<svg/>")
        self.assertIn('data-wiz-product="shellwiz"', self.page())
        self.assertIn('href="#install">Download</a>', self.page())
        self.assertIn('href="https://batchrouter.github.io/DocWiz/mailwiz/"', self.page())
        self.assertIn('src="./assets/mailwiz.svg"', self.page())
        link = '<a href="https://batchrouter.github.io/MailWiz/"'
        self.assertEqual(self.page().count(link + ' aria-current="page">MailWiz</a>'), 1)
        self.build(name="HashWiz")
        self.assertEqual(self.page().count(link + '>MailWiz</a>'), 1)

    def test_footer_leaves_out_a_project_without_a_published_website(self):
        links = apply.product_links({"HashWiz": {}, "NewWiz": {"live": False}}, "HashWiz")
        self.assertIn(">HashWiz<", links)
        self.assertNotIn("NewWiz", links)


if __name__ == "__main__":
    unittest.main()

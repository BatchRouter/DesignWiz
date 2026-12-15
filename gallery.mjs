// Build only the hosted demo. Keep the example and package independent of analytics.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const home = 'https://batchrouter.github.io/DesignWiz/';
const read = file => readFileSync(file, 'utf8');
const shared = file => read(join(process.argv[2], 'presentation/analytics', file));
const html = read('index.html');
assert.doesNotMatch(html + read('demo.js') + read('designwiz.css'), /wiz-analytics|googletagmanager|G-6HKJ3SD5HG/);
for (const workflow of ['ci', 'pages']) {
  assert.ok(read('.github/workflows/' + workflow + '.yml').includes('ref: ' + JSON.parse(read('tokens.json')).corewizRevision));
}

// Extend the pinned CoreWiz allowlist only for this real page. No demo paths or DocWiz aliases.
const anchor = '  const path = canonicalPath(location.pathname);';
const original = shared('wiz-analytics.js');
assert.equal(original.split(anchor).length, 2, 'Review the shared route table after CoreWiz changes');
const loader = original.replace(anchor, `  routes.set("/DesignWiz/", "DesignWiz");
  productByName.set("DesignWiz", "designwiz");
${anchor}`);

// Reuse the pinned browser fixture. Exercise the exact loader that will be published.
const temp = mkdtempSync(join(tmpdir(), 'designwiz-test-'));
try {
  writeFileSync(join(temp, 'wiz-analytics.js'), loader);
  writeFileSync(join(temp, 'gallery.test.mjs'), shared('wiz-analytics.test.mjs') + `
test("hosted gallery only emits a consented, canonical page view", () => {
  const env = environment({href: "${home}?search=private#appearance"});
  assert.equal(env.requests.length, 0);
  accept(env);
  env.load();
  assert.equal(env.events().length, 1);
  const [[, name, data]] = env.events();
  assert.equal(name, "page_view");
  assert.equal(data.wiz_site, "designwiz");
  assert.equal(data.wiz_product, "designwiz");
  assert.equal(data.page_location, "${home}");
  assert.equal(data.page_title, "DesignWiz");
  assert.ok(!JSON.stringify(data).includes("private"));
  for (const href of ["${home}preview/", origin + "/DocWiz/designwiz/", "https://example.org/DesignWiz/"]) {
    const other = environment({ href });
    assert.equal(other.requests.length, 0);
    assert.equal(other.options("prompt"), undefined);
    assert.equal(other.options("settings-button"), undefined);
  }
});
`);
  execFileSync(process.execPath, ['--test', join(temp, 'gallery.test.mjs')], {stdio: 'inherit'});
} finally {
  rmSync(temp, {recursive: true, force: true});
}

const page = html.replace('</head>', `  <meta name="description" content="Download 19 Wiz icons, explore 14 desktop palettes and try searchable settings. Reuse DesignWiz styles and accessible controls in your own projects.">
  <link rel="canonical" href="${home}">
  <link rel="stylesheet" href="wiz-analytics.css">
  <script defer src="wiz-analytics.js" data-measurement-id="G-6HKJ3SD5HG"></script>
</head>`).replace('</header>', `  <nav class="suite-links" aria-label="Wiz resources">
      <a href="/">Wiz tools</a>
      <a href="#marks">Icons</a>
      <a href="/DocWiz/designwiz/">Docs</a>
      <a href="https://github.com/BatchRouter/DesignWiz">GitHub</a>
      <a href="/StartWiz/#downloads">Downloads</a>
    </nav>
  </header>`).replace('<footer>', '<footer><a href="/">Wiz tools</a><a href="https://batchrouter.com/">Made by BatchRouter</a><a href="/DocWiz/privacy/">Privacy</a>');
assert.equal(page.match(/data-measurement-id=/g)?.length, 1);
assert.ok(page.includes('<footer><a href="/">Wiz tools</a>'));
assert.ok(page.includes('Made by BatchRouter') && page.includes('href="/DocWiz/designwiz/"'));
mkdirSync('_site/fonts', {recursive: true});
mkdirSync('_site/marks', {recursive: true});
const icons = [...html.matchAll(/<a href="(marks\/[a-z-]+\.svg)" download>/g)].map(match => match[1]);
assert.equal(new Set(icons).size, 19);
for (const path of icons) copyFileSync(path, join('_site', path));
for (const file of ['demo.js', 'designwiz.css', 'LICENSE', 'NOTICE', 'fonts/wiz-inter.ttf', 'fonts/Inter-LICENSE.txt', 'fonts/SOURCE.md']) {
  copyFileSync(file, join('_site', file));
}
writeFileSync('_site/demo.css', read('demo.css') + `
footer, .masthead, .suite-links { flex-wrap: wrap; align-items: center; }
.suite-links { display: flex; gap: 4px 16px; font-size: 13px; }
.suite-links a { display: inline-flex; align-items: center; min-height: 34px; }
.masthead .wiz-caption { margin-right: auto; }
@media (max-width: 720px) {
  .masthead { row-gap: 4px; }
  .suite-links { width: 100%; gap: 2px 12px; }
}
`);
writeFileSync('_site/index.html', page);
writeFileSync('_site/wiz-analytics.js', loader);
writeFileSync('_site/wiz-analytics.css', shared('wiz-analytics.css'));
writeFileSync('_site/sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${home}</loc></url></urlset>
`);

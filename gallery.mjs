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
const sunsetCatalog = ['icons/catalog.json', 'icons/catalog.js'];
const sunsetIcons = JSON.parse(read(sunsetCatalog[0])).map(({ id }) => `icons/svg/${id}.svg`);
assert.doesNotMatch(html + read('demo.js') + read('designwiz.css') + read('icons/catalog.js'), /wiz-analytics|googletagmanager|G-6HKJ3SD5HG/);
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

// Keep website navigation outside the interactive palette preview.
const presentation = join(process.argv[2], 'presentation');
const palettes = Object.keys(JSON.parse(read('tokens.json')).palettes);
const suite = new URL('/', home).href;
const source = 'https://github.com/BatchRouter/DesignWiz';
const products = ['StartWiz', 'SpaceWiz', 'SearchWiz', 'CopyWiz', 'ZipWiz', 'McpWiz', 'CoreWiz',
  'DiskWiz', 'ApiWiz', 'GrepWiz', 'HashWiz', 'WatchWiz', 'BenchWiz', 'DocWiz',
  'ShellWiz', 'FileWiz', 'KeyWiz', 'ExeWiz', 'StoreWiz', 'TaskWiz', 'BootWiz', 'SortWiz', 'LoginWiz', 'DesignWiz'];
assert.deepEqual(products.slice(0, -1).map(name => name.toLowerCase()).sort(), [...palettes].sort());
// LoginWiz has no page of its own yet.
const links = products.filter(name => name !== 'LoginWiz').map(name =>
  `          <li><a href="${suite}${name}/"${name === 'DesignWiz' ? ' aria-current="page"' : ''}>${name}</a></li>`
).join('\n');
const values = {
  product_key: 'corewiz', product_name: 'DesignWiz', home_href: './', main_id: 'patterns',
  mark_href: 'icons/svg/designwiz.svg', suite_href: suite, docs_href: suite + 'DocWiz/designwiz/',
  source_href: source, action_href: '#marks', action_label: 'Get icons', product_links: links,
  license_href: source + '/blob/main/LICENSE', sitemap_href: './sitemap.xml',
};
function template(name) {
  return read(join(presentation, name + '.html')).replaceAll('\r\n', '\n').replace(/\$(\w+)/g, (_, key) => {
    assert.ok(Object.hasOwn(values, key), 'Missing template value ' + key);
    return values[key];
  });
}
// The hosted gallery replaces the offline header with CoreWiz navigation.
// Apply the same product artwork to the links after expanding the template.
function galleryHeader() {
  const icons = new Map([
    ['Wiz tools', 'windows-tools'],
    ['Docs', 'file-document'],
    ['GitHub', 'file-code'],
    [values.action_label, 'folder-downloads'],
  ]);
  const header = template('header').replace(/>([^<>]+)<\/a>/g, (original, label) => {
    const icon = icons.get(label);
    if (!icon) return original;
    const svg = read(`icons/svg/${icon}.svg`).trim().replace('width="32" height="32"',
      `width="18" height="18" data-wiz-nav-icon="${icon}" aria-hidden="true" focusable="false" style="flex:none;margin-inline-end:.375rem;vertical-align:middle"`);
    return `>${svg}${label}</a>`;
  });
  for (const icon of icons.values()) assert.ok(header.includes(`data-wiz-nav-icon="${icon}"`), icon);
  return header;
}
const page = html
  .replace('<html lang="en" class="wiz-chrome" data-wiz-product="corewiz">', '<html lang="en">')
  .replace('</head>', `  <meta name="description" content="Download Wiz product marks and browse Wiz Sunset icons for Windows. Explore ${palettes.length} desktop palettes and try searchable settings.">
  <link rel="canonical" href="${home}">
  <link rel="stylesheet" href="wiz-shell.css">
  <style>body { font: 1rem/1.5 var(--wiz-font); background: #111821; }</style>
  <link rel="stylesheet" href="wiz-analytics.css">
  <script defer src="wiz-analytics.js" data-measurement-id="G-6HKJ3SD5HG"></script>
</head>`)
  .replace(/<a class="skip-link"[\s\S]*?<\/header>/, galleryHeader() +
    '<div class="wiz-chrome" data-palette-preview data-wiz-product="corewiz">')
  .replace('<main id="patterns">', '<main id="patterns" tabindex="-1">')
  .replace(/      <footer>.*?<\/footer>\r?\n/, '')
  .replace('</body>', '</div>\n' + template('footer').replace(/(<li><a href="\.\/sitemap\.xml">Sitemap<\/a><\/li>)/,
    '$1\n          <li><a href="/DocWiz/privacy/">Privacy</a></li>') + '</body>');
assert.equal(page.match(/data-measurement-id=/g)?.length, 1);
assert.equal(page.match(/data-wiz-nav-icon=/g)?.length, 4);
assert.ok(page.includes('wiz-chrome wiz-header') && page.includes('wiz-chrome wiz-footer'));
assert.ok(page.includes('Made by') && page.includes('/DocWiz/designwiz/') && page.includes('/DocWiz/privacy/'));

mkdirSync('_site/fonts', {recursive: true});
mkdirSync('_site/marks', {recursive: true});
mkdirSync('_site/icons/svg', {recursive: true});
const marks = [...html.matchAll(/<a href="(marks\/[a-z-]+\.svg)" download>/g)].map(match => match[1]);
assert.equal(new Set(marks).size, 25);
for (const path of [...marks, ...sunsetCatalog, ...sunsetIcons]) copyFileSync(path, join('_site', path));
for (const file of ['demo.js', 'designwiz.css', 'LICENSE', 'NOTICE', 'fonts/wiz-inter.ttf', 'fonts/Inter-LICENSE.txt', 'fonts/SOURCE.md']) {
  copyFileSync(file, join('_site', file));
}
copyFileSync('demo.css', '_site/demo.css');
copyFileSync(join(presentation, 'wiz-shell.css'), '_site/wiz-shell.css');
copyFileSync(join(presentation, 'fonts/wiz-inter.woff2'), '_site/wiz-inter.woff2');
writeFileSync('_site/index.html', page);
writeFileSync('_site/wiz-analytics.js', loader);
writeFileSync('_site/wiz-analytics.css', shared('wiz-analytics.css'));
writeFileSync('_site/sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${home}</loc></url></urlset>
`);

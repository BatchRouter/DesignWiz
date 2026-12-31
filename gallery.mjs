// Build only the hosted demo. Keep the example and package independent of analytics.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const home = 'https://batchrouter.github.io/DesignWiz/';
const read = file => readFileSync(file, 'utf8');
const shared = file => read(join('website/analytics', file));
const html = read('index.html');
const sunsetCatalog = ['icons/catalog.json', 'icons/catalog.js'];
const sunsetIcons = JSON.parse(read(sunsetCatalog[0])).map(({ id }) => `icons/svg/${id}.svg`);
assert.doesNotMatch(html + read('demo.js') + read('designwiz.css') + read('icons/catalog.js'), /wiz-analytics|googletagmanager|G-6HKJ3SD5HG/);

// Extend the shared allowlist only for this real page. No demo paths or DocWiz aliases.
const anchor = '  const path = canonicalPath(location.pathname);';
const original = shared('wiz-analytics.js');
assert.equal(original.split(anchor).length, 2, 'Review the shared route table');
const loader = original.replace(anchor, `  routes.set("/DesignWiz/", "DesignWiz");
  productByName.set("DesignWiz", "designwiz");
${anchor}`);

// Reuse the shared browser fixture. Exercise the exact loader that will be published.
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
const palettes = Object.keys(JSON.parse(read('tokens.json')).palettes);
const suite = 'https://batchrouter.github.io/';
const source = 'https://github.com/BatchRouter/DesignWiz';
const { version } = JSON.parse(read('package.json'));
const downloads = `${source}/releases/download/v${version}`;
const galleryZip = `DesignWiz-gallery-${version}.zip`;
const projects = JSON.parse(read('website/projects.json'));
// MailWiz uses ShellWiz colours and supplies its own mark.
const names = projects.filter(project => !project.palette).map(({ name }) => name.toLowerCase());
for (const { palette } of projects) if (palette) assert.ok(palettes.includes(palette));
// LoginWiz has a palette but no page of its own yet.
assert.deepEqual([...names, 'loginwiz'].sort(), [...palettes, 'designwiz'].sort());
const links = projects.filter(({ live = true }) => live).map(({ name }) =>
  `          <li><a href="${suite}${name}/"${name === 'DesignWiz' ? ' aria-current="page"' : ''}>${name}</a></li>`
).join('\n');
const values = {
  product_key: 'corewiz', product_name: 'DesignWiz', home_href: './', main_id: 'patterns',
  mark_href: 'icons/svg/designwiz.svg', suite_href: suite + 'StartWiz/#downloads', docs_href: suite + 'DocWiz/designwiz/',
  source_href: source, action_href: '#marks', action_label: 'Get icons', product_links: links,
  license_href: source + '/blob/main/LICENSE', sitemap_href: './sitemap.xml',
};
function template(name, fields = values) {
  return read(join('website', name + '.html')).replaceAll('\r\n', '\n').trimEnd().replace(/\$(\w+)/g, (_, key) => {
    assert.ok(Object.hasOwn(fields, key), 'Missing template value ' + key);
    return fields[key];
  });
}

// Pages serves the same error document at any depth under /DesignWiz/.
const root = new URL(home).pathname;
const missingValues = {
  ...values, main_id: 'main', home_href: root, action_href: root + '#marks',
  mark_href: root + values.mark_href, sitemap_href: root + 'sitemap.xml',
  product_links: links.replace(' aria-current="page"', ''),
};
const missing = template('404', missingValues)
  .replace(/<!-- wiz:assets -->\s*<!-- \/wiz:assets -->/, `<link rel="stylesheet" href="${root}wiz-shell.css">`)
  .replace(/<!-- wiz:header -->\s*<!-- \/wiz:header -->/, template('header', missingValues))
  .replace(/<!-- wiz:footer -->\s*<!-- \/wiz:footer -->/, template('footer', missingValues));
assert.ok(missing.includes('<meta name="robots" content="noindex">'));
assert.ok(missing.includes('href="#main"') && missing.includes('<main id="main" tabindex="-1">'));
assert.ok(missing.includes(`href="${root}#marks"`) && missing.includes(`href="${root}">Go to DesignWiz</a>`));
assert.ok(missing.includes(`href="${root}wiz-shell.css"`) && missing.includes(missingValues.product_links));
assert.doesNotMatch(missing, /aria-current|<!-- wiz:|<script|rel="canonical"/);
for (const [, url] of missing.matchAll(/(?:src|href)="([^"]+)"/g)) {
  assert.ok(url === '#main' || url.startsWith(root) || url.startsWith('https://'), 'Relative error page link: ' + url);
}

const title = 'DesignWiz | Icons, colours and controls for Wiz apps';
const description = `Download Wiz product marks and browse Wiz Sunset icons for Windows. Explore ${palettes.length} desktop palettes and try searchable settings.`;
const card = home + 'social-card.png';
const cardAlt = 'DesignWiz with the icons of the Wiz apps.';
const structured = {
  '@context': 'https://schema.org', '@type': 'WebPage', name: title, description, url: home, image: card,
  publisher: { '@type': 'Organization', name: 'BatchRouter', url: 'https://batchrouter.com' },
};
const page = html
  .replace('<title>DesignWiz Pattern Library</title>', `<title>${title}</title>`)
  .replace('<html lang="en" class="wiz-chrome" data-wiz-product="corewiz">', '<html lang="en">')
  .replace('</head>', `  <meta name="description" content="${description}">
  <meta name="theme-color" content="#111821">
  <meta name="robots" content="max-image-preview:large">
  <meta property="og:type" content="website">
  <meta property="og:site_name" content="DesignWiz">
  <meta property="og:title" content="${title}">
  <meta property="og:description" content="${description}">
  <meta property="og:url" content="${home}">
  <meta property="og:image" content="${card}">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="${cardAlt}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="${title}">
  <meta name="twitter:description" content="${description}">
  <meta name="twitter:image" content="${card}">
  <meta name="twitter:image:alt" content="${cardAlt}">
  <script type="application/ld+json">${JSON.stringify(structured)}</script>
  <link rel="canonical" href="${home}">
  <link rel="stylesheet" href="wiz-shell.css">
  <style>
    body { font: 1rem/1.5 var(--wiz-font); background: #111821; }
    .gallery-downloads { display: flex; flex-wrap: wrap; gap: .5rem 1rem; margin-top: 1rem; }
  </style>
  <link rel="stylesheet" href="wiz-analytics.css">
  <script defer src="wiz-analytics.js" data-measurement-id="G-6HKJ3SD5HG"></script>
</head>`)
  .replace(/<a class="skip-link"[\s\S]*?<\/header>/, template('header') +
    '<div class="wiz-chrome" data-palette-preview data-wiz-product="corewiz">')
  .replace('<main id="patterns">', '<main id="patterns" tabindex="-1">')
  .replace(/(<section class="intro">[\s\S]*?<\/p>)/, `$1
          <nav class="gallery-downloads" aria-label="DesignWiz downloads">
            <a href="${source}/releases/tag/v${version}">DesignWiz v${version}</a>
            <a href="${downloads}/${galleryZip}">Download offline gallery (ZIP)</a>
            <a href="${downloads}/SHA256SUMS">SHA-256 checksums</a>
          </nav>`)
  .replace(/      <footer>.*?<\/footer>\r?\n/, '')
  .replace('</body>', '</div>\n' + template('footer') + '\n</body>');
assert.equal(page.match(/data-measurement-id=/g)?.length, 1);
assert.ok(!page.includes('data-wiz-nav-icon'));
assert.ok(page.includes(`<title>${title}</title>`));
assert.equal(page.match(/name="twitter:image:alt"/g)?.length, 1);
assert.deepEqual(JSON.parse(page.match(/<script type="application\/ld\+json">(.+?)<\/script>/)[1]), structured);
assert.ok(page.includes(`href="${source}/releases/tag/v${version}"`));
assert.ok(page.includes(`href="${downloads}/${galleryZip}"`));
assert.ok(page.includes(`href="${downloads}/SHA256SUMS"`));
assert.ok(page.includes('wiz-chrome wiz-header') && page.includes('wiz-chrome wiz-footer'));
assert.ok(page.includes('Made by') && page.includes('/DocWiz/designwiz/') && page.includes('/DocWiz/privacy/'));

mkdirSync('_site/fonts', {recursive: true});
mkdirSync('_site/marks', {recursive: true});
mkdirSync('_site/icons/svg', {recursive: true});
const marks = [...html.matchAll(/<a href="(marks\/[a-z-]+\.svg)" download>/g)].map(match => match[1]);
assert.equal(new Set(marks).size, 28);
for (const path of [...marks, ...sunsetCatalog, ...sunsetIcons]) copyFileSync(path, join('_site', path));
for (const file of ['demo.js', 'designwiz.css', 'LICENSE', 'NOTICE', 'fonts/wiz-inter.ttf', 'fonts/Inter-LICENSE.txt', 'fonts/SOURCE.md']) {
  copyFileSync(file, join('_site', file));
}
copyFileSync('demo.css', '_site/demo.css');
copyFileSync('website/designwiz-card.png', '_site/social-card.png');
copyFileSync('website/styles/wiz-shell.css', '_site/wiz-shell.css');
copyFileSync('website/fonts/wiz-inter.woff2', '_site/wiz-inter.woff2');
writeFileSync('_site/index.html', page);
writeFileSync('_site/404.html', missing + '\n');
writeFileSync('_site/wiz-analytics.js', loader);
writeFileSync('_site/wiz-analytics.css', shared('wiz-analytics.css'));
writeFileSync('_site/sitemap.xml', `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${home}</loc></url></urlset>
`);

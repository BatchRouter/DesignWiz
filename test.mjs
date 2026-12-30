import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { runInNewContext } from 'node:vm';
import { palette } from './tokens.mjs';

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8').replace(/^\uFEFF/, '');
const css = read('designwiz.css').replaceAll('\r\n', '\n');
const demoCss = read('demo.css');
const html = read('index.html');
const pkg = JSON.parse(read('package.json'));
const tokens = JSON.parse(read('tokens.json'));

const cssKeys = [...css.matchAll(/\.wiz-chrome\[data-wiz-product="([^"]+)"\]/g)].map((match) => match[1]);
const demoKeys = [...html.matchAll(/name="palette" value="([^"]+)"/g)].map((match) => match[1]);
assert.deepEqual(cssKeys, Object.keys(tokens.palettes));
assert.deepEqual(demoKeys, cssKeys);
for (const product of cssKeys) {
  const swatch = html.match(new RegExp('name="palette" value="' + product + '"[^\\n]+--swatch:#([\\da-f]+)'));
  assert.equal(swatch?.[1], palette(product).accent, product + ' swatch');
}
assert.match(css, new RegExp('inline-size: ' + tokens.controls.mark + 'px;\\r?\\n  block-size: ' + tokens.controls.mark + 'px;'));
assert.ok(css.includes('.wiz-switch { inline-size: ' + tokens.controls.switchWidth + 'px;'));
const { sliderRail, sliderKnob } = tokens.controls;
for (const part of ['-webkit-slider-runnable-track', '-moz-range-track']) {
  assert.ok(css.includes('.wiz-slider::' + part + ' {\n  block-size: ' + sliderRail + 'px;'), part);
}
for (const part of ['-webkit-slider-thumb', '-moz-range-thumb']) {
  const rule = css.split('.wiz-slider::' + part + ' {')[1].split('}')[0];
  assert.ok(rule.includes('  block-size: ' + sliderKnob * 2 + 'px;'), part);
}
assert.equal(css.split('calc(' + sliderKnob + 'px + (100% - ' + sliderKnob * 2 + 'px) * var(--wiz-slider-part, 0))').length, 3);

const paneIds = [...html.matchAll(/class="wiz-settings-page"[^>]+aria-controls="([^"]+)"/g)]
  .map((match) => match[1]);
assert.deepEqual(paneIds, ['settings-appearance', 'settings-taskbar', 'settings-search-pane', 'settings-advanced']);
for (const id of paneIds) assert.ok(html.includes('id="' + id + '" data-settings-keywords='));
assert.ok(css.includes('.wiz-settings-page:focus-visible'));

function fileHash(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}
assert.ok(demoCss.includes('url("fonts/wiz-inter.ttf")'));
for (const font of ['fonts/wiz-inter.ttf', 'crates/wiz-ui/fonts/wiz-inter.ttf']) {
  assert.equal(fileHash(readFileSync(new URL(font, import.meta.url))), tokens.fontSha256, font);
}
assert.ok(read('fonts/Inter-LICENSE.txt').includes('SIL OPEN FONT LICENSE'));
assert.equal(pkg.name, '@batchrouter/designwiz');
assert.ok(html.includes('Pattern library <span>v' + pkg.version + '</span>'));
assert.ok(css.startsWith('/*! DesignWiz ' + pkg.version + ' | Apache-2.0 */'));
assert.equal(pkg.exports['.'], './designwiz.css');
assert.equal(pkg.exports['./marks/*.svg'], './marks/*.svg');
assert.ok(pkg.files.includes('designwiz.css'));
assert.ok(pkg.files.includes('marks/*.svg'));
const actualMarks = readdirSync(new URL('./marks/', import.meta.url)).filter(file => file.endsWith('.svg')).sort();
const galleryMarks = [...html.matchAll(/<a href="marks\/([a-z-]+\.svg)" download>/g)].map(match => match[1]).sort();
const productFiles = [...Object.keys(tokens.palettes), 'designwiz', 'wiz-tools'].map(id => `${id}.svg`).sort();
assert.deepEqual(actualMarks, productFiles);
assert.deepEqual(galleryMarks, actualMarks);
assert.ok(read('README.md').includes('src="marks/designwiz.svg"'));
assert.match(html, /<link rel="icon" href="icons\/svg\/designwiz\.svg"/);

const sunsetExports = ['icons/svg/*.svg', 'icons/catalog.json', 'icons/catalog.js'];
for (const file of sunsetExports) {
  assert.equal(pkg.exports[`./${file}`], `./${file}`);
  assert.ok(pkg.files.includes(file));
}
const sunsetCatalog = JSON.parse(read('icons/catalog.json'));
const sunsetGroups = ['Apps', 'Files', 'Products', 'System', 'Tools'];
for (const { id, group } of sunsetCatalog) {
  assert.match(id, /^[a-z0-9]+(?:-[a-z0-9]+)*$/);
  assert.ok(sunsetGroups.includes(group), `Unknown category for ${id}: ${group}`);
}
assert.deepEqual([...new Set(sunsetCatalog.map(({ group }) => group))].sort(), sunsetGroups);
const galleryGroups = html.match(/<select[^>]+id="sunset-group">([\s\S]*?)<\/select>/)[1];
assert.deepEqual([...galleryGroups.matchAll(/<option>([^<]+)<\/option>/g)].map(([, group]) => group), sunsetGroups);
assert.deepEqual(sunsetCatalog.filter(({ group }) => group === 'Products').map(({ id }) => `${id}.svg`).sort(), productFiles);
for (const file of productFiles) {
  assert.deepEqual(readFileSync(new URL(`marks/${file}`, import.meta.url)),
                   readFileSync(new URL(`icons/svg/${file}`, import.meta.url)), file);
}
assert.deepEqual(readFileSync(new URL('.github/wiz-mark.svg', import.meta.url)),
                 readFileSync(new URL('icons/svg/designwiz.svg', import.meta.url)));
const actualSunsetSvg = readdirSync(new URL('./icons/svg/', import.meta.url)).filter(file => file.endsWith('.svg')).sort();
assert.deepEqual(sunsetCatalog.map(({ id }) => `${id}.svg`).sort(), actualSunsetSvg);
const offlineCatalog = {};
runInNewContext(read('icons/catalog.js'), offlineCatalog);
assert.deepEqual(JSON.parse(JSON.stringify(offlineCatalog.wizIcons)), sunsetCatalog);
assert.match(html, /<script defer src="icons\/catalog\.js"><\/script>\s+<script defer src="demo\.js"><\/script>/);

console.log('Verified ' + cssKeys.length + ' web palettes, the icons, control sizes, Settings panels and package export.');

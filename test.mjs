import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { strict as assert } from 'node:assert';
import { runInNewContext } from 'node:vm';

const read = (file) => readFileSync(new URL(file, import.meta.url), 'utf8').replace(/^\uFEFF/, '');
const css = read('designwiz.css');
const demoCss = read('demo.css');
const html = read('index.html');
const pkg = JSON.parse(read('package.json'));
const tokens = JSON.parse(read('tokens.json'));

function blend(from, to, p) {
  return [0, 2, 4].map((i) => {
    const a = Number.parseInt(from.slice(i, i + 2), 16);
    const b = Number.parseInt(to.slice(i, i + 2), 16);
    return Math.round((a * (100 - p) + b * p) / 100).toString(16).padStart(2, '0');
  }).join('');
}
const cssKeys = [...css.matchAll(/\.wiz-chrome\[data-wiz-product="([^"]+)"\]/g)].map((match) => match[1]);
const demoKeys = [...html.matchAll(/name="palette" value="([^"]+)"/g)].map((match) => match[1]);
assert.deepEqual(cssKeys, Object.keys(tokens.palettes));
assert.deepEqual(demoKeys, cssKeys);
for (const [product, hexes] of Object.entries(tokens.palettes)) {
  const values = hexes.split(' ');
  const [, raised, line, , accent] = values;
  const surface = blend(raised, line, 35);
  const hover = blend(surface, accent, 12);
  const active = blend(surface, accent, 22);
  const block = css.split('.wiz-chrome[data-wiz-product="' + product + '"] {')[1].split('}')[0];
  const base = Object.fromEntries(tokens.colors.map((name, i) => [name, values[i]]));
  for (const [name, value] of Object.entries({ ...base, surface, hover, active })) {
    assert.ok(block.includes('--wiz-chrome-' + name + ': #' + value + ';'), product + ' ' + name);
  }
  const swatch = html.match(new RegExp('name="palette" value="' + product + '"[^\\n]+--swatch:#([\\da-f]+)'));
  assert.equal(swatch?.[1], accent, product + ' swatch');
}
const px = (token) => Number(css.match(new RegExp('--wiz-' + token + ': (\\d+)px;'))[1]);
assert.deepEqual(tokens.spacing, Array.from({ length: 9 }, (_, i) => px('space-' + (i + 1))));
assert.equal(px('control-height'), tokens.controls.height);
assert.equal(px('type-body'), tokens.controls.body);
assert.equal(px('type-caption'), tokens.controls.caption);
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
assert.equal(fileHash(readFileSync(new URL('fonts/wiz-inter.ttf', import.meta.url))), tokens.fontSha256);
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
const productFiles = [...Object.keys(tokens.palettes), 'designwiz', 'taskwiz', 'wiz-tools'].map(id => `${id}.svg`).sort();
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

const corewiz = process.argv[2];
if (corewiz) {
  const source = (file) => readFileSync(join(corewiz, 'crates/wiz-ui/src', file), 'utf8');
  const palettes = Object.fromEntries([...source('palette.rs').matchAll(/Self::(\w+) => Palette::new\((.*?)\),/g)]
    .map(([, name, colors]) => [name.toLowerCase(), colors.split(', ').map((color) => color.slice(2)).join(' ')]));
  assert.deepEqual(palettes, tokens.palettes);
  assert.equal(fileHash(readFileSync(join(corewiz, 'crates/wiz-ui/fonts/wiz-inter.ttf'))), tokens.fontSha256);
  const unit = (file, key) => Number(file.match(new RegExp('const ' + key + ': f32 = ([0-9.]+);'))[1]);
  const ui = source('lib.rs');
  assert.equal(unit(ui, 'CONTROL_HEIGHT'), tokens.controls.height);
  // Older upstream tags contain the same palettes but predate selection metrics.
  const metrics = ui.match(/const SPACE: \[f32; \d+\] = \[([^\]]+)\]/);
  if (metrics) {
    assert.deepEqual(metrics[1].split(',').map(Number), tokens.spacing);
    assert.equal(unit(ui, 'BODY'), tokens.controls.body);
    assert.equal(unit(ui, 'CAPTION'), tokens.controls.caption);
  }
  if (existsSync(join(corewiz, 'crates/wiz-ui/src/selection.rs'))) {
    const selection = source('selection.rs');
    assert.equal(unit(selection, 'MARK_HEIGHT'), tokens.controls.mark);
    assert.equal(unit(selection, 'SWITCH_WIDTH'), tokens.controls.switchWidth);
  }
  if (existsSync(join(corewiz, 'crates/wiz-ui/src/slider.rs'))) {
    const slider = source('slider.rs');
    assert.equal(unit(slider, 'RAIL'), sliderRail);
    assert.equal(unit(slider, 'KNOB'), sliderKnob);
  }
  console.log('Verified the CoreWiz palettes, font and available Rust metrics.');
}
console.log('Verified ' + cssKeys.length + ' web palettes, derived fills, control metrics, Settings panels and package export.');

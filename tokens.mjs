// Writes the colors and sizes of tokens.json into the web styles and the Rust
// controls. With --check it only looks whether they are up to date.
import { strict as assert } from 'node:assert';
import { readFileSync, writeFileSync } from 'node:fs';

const file = (name) => new URL(name, import.meta.url);
const read = (name) => readFileSync(file(name), 'utf8').replace(/\r\n/g, '\n');
const tokens = JSON.parse(read('tokens.json'));
const START = '/* tokens: made from tokens.json by tokens.mjs */\n';
const END = '/* end of tokens */\n';

/** `part` percent of the way from one color to another, as `mix` in palette.rs. */
export function blend(from, to, part) {
  return [0, 2, 4].map((at) => {
    const [a, b] = [from, to].map((color) => Number.parseInt(color.slice(at, at + 2), 16));
    return Math.round((a * (100 - part) + b * part) / 100).toString(16).padStart(2, '0');
  }).join('');
}

/** The colors of one product by name, with those that are mixed from them. */
export function palette(product) {
  const colors = tokens.palettes[product].split(' ');
  const base = Object.fromEntries(tokens.parts.map((part, at) => [part, colors[at]]));
  const { surface, hover, active } = tokens.blends;
  base.surface = blend(base.raised, base.line, surface);
  base.hover = blend(base.surface, base.accent, hover);
  base.active = blend(base.surface, base.accent, active);
  return base;
}

function css() {
  const rule = (selector, values) =>
    `${selector} {\n${values.map(([name, value]) => `  --wiz-${name}: ${value};\n`).join('')}}\n`;
  const products = Object.keys(tokens.palettes).map((product, at) => {
    const own = `.wiz-chrome[data-wiz-product="${product}"]`;
    const colors = Object.entries(palette(product));
    return rule(at ? own : `.wiz-chrome,\n${own}`, colors.map(([name, color]) => [`chrome-${name}`, `#${color}`]));
  });
  const shadow = ({ right, down, blur }) => `${right}px ${down}px ${blur}px rgb(0 0 0 / 38%)`;
  const shared = rule('.wiz-chrome', [
    ['chrome-text', `#${tokens.colors.text}`],
    ['chrome-ink', `#${tokens.colors.ink}`],
    ['error', `#${tokens.colors.danger}`],
    ['warning', `#${tokens.colors.warning}`],
    ...tokens.spacing.map((space, at) => [`space-${at + 1}`, `${space}px`]),
    ['radius', `${tokens.corners.control}px`],
    ['radius-panel', `${tokens.corners.panel}px`],
    ['radius-window', `${tokens.corners.window}px`],
    ['radius-window-small', `${tokens.corners.windowSmall}px`],
    ['line', `${tokens.lines.thin}px`],
    ['line-thick', `${tokens.lines.thick}px`],
    ['control-height', `${tokens.controls.height}px`],
    ['type-caption', `${tokens.text.caption}px`],
    ['type-body', `${tokens.text.body}px`],
    ['shadow-popup', shadow(tokens.shadows.popup)],
    ['shadow-window', shadow(tokens.shadows.window)],
    ['shadow-frame', shadow(tokens.shadows.frame)],
  ]);
  return [...products, shared].join('\n');
}

function rust() {
  const number = (value) => (Number.isInteger(value) ? `${value}.0` : `${value}`);
  const lines = [
    '//! Colors and sizes, made from `tokens.json` by `tokens.mjs`. Change them there.',
    '',
    `pub const SPACE: [f32; ${tokens.spacing.length}] = [${tokens.spacing.map(number).join(', ')}];`,
  ];
  const size = (name, value) => lines.push(`pub const ${name}: f32 = ${number(value)};`);
  for (const [name, value] of Object.entries(tokens.text)) size(name.toUpperCase(), value);
  for (const [name, value] of Object.entries(tokens.controls)) {
    size(`CONTROL_${name.replace(/[A-Z]/g, (letter) => `_${letter}`).toUpperCase()}`, value);
  }
  for (const [name, value] of Object.entries(tokens.corners)) {
    lines.push(`pub const CORNER_${name.replace(/[A-Z]/g, (letter) => `_${letter}`).toUpperCase()}: u8 = ${value};`);
  }
  for (const [name, value] of Object.entries(tokens.lines)) size(`LINE_${name.toUpperCase()}`, value);
  lines.push('/// Space around a window for the shadow we draw.');
  size('FRAME_ROOM', tokens.frameRoom);
  for (const [name, value] of Object.entries(tokens.colors)) {
    lines.push(`pub const ${name.toUpperCase()}_COLOR: u32 = 0x${value};`);
  }
  for (const [name, part] of Object.entries(tokens.blends)) {
    lines.push(`pub const ${name.toUpperCase()}_PART: u32 = ${part};`);
  }
  for (const [name, { right, down, blur }] of Object.entries(tokens.shadows)) {
    lines.push('/// To the right, down, and how soft.');
    lines.push(`pub const ${name.toUpperCase()}_SHADOW: ([i8; 2], u8) = ([${right}, ${down}], ${blur});`);
  }
  const products = Object.entries(tokens.palettes);
  lines.push('', '/// Background, raised, line, muted and accent of each product.');
  lines.push('#[rustfmt::skip]');
  lines.push(`pub const PALETTES: [(&str, [u32; ${tokens.parts.length}]); ${products.length}] = [`);
  for (const [product, colors] of products) {
    const list = colors.split(' ').map((color) => `0x${color}`).join(', ');
    lines.push(`    ("${product}", [${list}]),`);
  }
  lines.push('];', '');
  return lines.join('\n');
}

if (process.argv[1] && import.meta.url === new URL(`file://${process.argv[1]}`).href) {
  assert.deepEqual(tokens.parts, ['bg', 'raised', 'line', 'muted', 'accent']);
  const styles = read('designwiz.css');
  const [before, rest] = styles.split(START);
  const after = rest.split(END)[1];
  const made = {
    'designwiz.css': before + START + css() + END + after,
    'crates/wiz-ui/src/tokens.rs': rust(),
  };
  const check = process.argv.includes('--check');
  for (const [name, text] of Object.entries(made)) {
    if (!check) writeFileSync(file(name), text);
    else assert.equal(read(name), text, `${name} is not up to date. Run: node tokens.mjs`);
  }
  console.log(check ? 'The web styles and the Rust controls match tokens.json.' : `Wrote ${Object.keys(made).join(' and ')}.`);
}

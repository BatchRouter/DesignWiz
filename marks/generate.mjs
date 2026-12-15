import assert from "node:assert/strict";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";

const palettes = JSON.parse(readFileSync(new URL("../tokens.json", import.meta.url), "utf8")).palettes;
const extraPalettes = {
  designwiz: ["11282a", "a6eee4"],
  filewiz: ["101818", "78e7bb"],
  keywiz: ["171916", "f7d56f"],
  shellwiz: ["111821", "82c9ff"],
  "wiz-tools": ["171916", "f7d56f"],
};

const path = d => `<path d="${d}"/>`;
const solid = d => `<path d="${d}" fill="currentColor" stroke="none"/>`;
const circle = (cx, cy, r) => `<circle cx="${cx}" cy="${cy}" r="${r}"/>`;
const rect = (x, y, width, height, rx = 2) =>
  `<rect x="${x}" y="${y}" width="${width}" height="${height}" rx="${rx}"/>`;

// All pictograms use the same rounded stroke and fit inside a 36-unit live area.
const symbols = {
  apiwiz: [
    path("M16 24h31m-7-7 7 7-7 7"),
    path("M48 40H17m7-7-7 7 7 7"),
  ],
  benchwiz: [
    solid("M15 38a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v10H15Zm12-9a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v19H27Zm12-10a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v29H39Z"),
  ],
  copywiz: [
    path("M16 36V20a4 4 0 0 1 4-4h16"),
    rect(24, 24, 24, 24, 4),
  ],
  corewiz: [
    path("m32 16 17 10-17 10-17-10 17-10Z"),
    path("m15 38 17 10 17-10"),
  ],
  designwiz: [
    path("m32 15 16 17-16 17-16-17 16-17Z"),
    solid("M32 25l7 7-7 7-7-7Z"),
  ],
  diskwiz: [
    rect(15, 17, 34, 30, 5),
    path("M15 35h34"),
    solid("M39 41a2.5 2.5 0 1 1 5 0 2.5 2.5 0 0 1-5 0Z"),
    path("M21 41h7"),
  ],
  docwiz: [
    path("M32 22c-4-4-9-5-17-5v29c8 0 13 1 17 4 4-3 9-4 17-4V17c-8 0-13 1-17 5Zm0 0v28"),
  ],
  filewiz: [
    path("M16 20h12l5 5h11a4 4 0 0 1 4 4v15a4 4 0 0 1-4 4H20a4 4 0 0 1-4-4V20Z"),
    path("M16 32h32"),
  ],
  grepwiz: [
    path("M20 17h-5v30h5m24-30h5v30h-5"),
    path("M25 25h14m-14 7h10m-10 7h14"),
  ],
  hashwiz: [
    path("m28 16-6 32m20-32-6 32M17 26h32M15 38h32"),
  ],
  keywiz: [
    circle(25, 27, 9.5),
    path("m32 34 15 15m-4-4 5-5"),
  ],
  mcpwiz: [
    path("M32 24v10m-13 7 13-7 13 7"),
    circle(32, 19, 5),
    circle(15.5, 43, 4.5),
    circle(48.5, 43, 4.5),
  ],
  searchwiz: [
    circle(27, 27, 11),
    path("m35 35 13 13"),
  ],
  shellwiz: [
    rect(15, 16, 34, 24, 5),
    path("M23 48h18"),
    path("M24 28h6m4 0h6"),
  ],
  spacewiz: [
    solid("M19 15h11v34H19a4 4 0 0 1-4-4V19a4 4 0 0 1 4-4Zm15 0h11a4 4 0 0 1 4 4v14H34Zm0 22h15v8a4 4 0 0 1-4 4H34Z"),
  ],
  startwiz: [
    path("M32 15v20m-8-8 8 8 8-8"),
    path("M15 39v5a4 4 0 0 0 4 4h26a4 4 0 0 0 4-4v-5"),
  ],
  watchwiz: [
    path("M13 33h9l5-12 8 22 6-12h10"),
  ],
  "wiz-tools": [
    solid("M17 16h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H17a2 2 0 0 1-2-2V18a2 2 0 0 1 2-2Zm0 18h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H17a2 2 0 0 1-2-2V36a2 2 0 0 1 2-2Zm18 0h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H35a2 2 0 0 1-2-2V36a2 2 0 0 1 2-2Z"),
    solid("M41 14l9 9-9 9-9-9Z"),
  ],
  zipwiz: [
    rect(16, 16, 32, 32, 6),
    path("M32 17v17m-4-9h4m0 7h4m-7 7h6"),
  ],
};

function channels(color) {
  return [0, 2, 4].map(pos => parseInt(color.slice(pos, pos + 2), 16));
}

function mix(a, b, weight) {
  const lower = channels(a);
  const upper = channels(b);
  return lower.map((value, i) => Math.round(value * (1 - weight) + upper[i] * weight)
    .toString(16).padStart(2, "0")).join("");
}

function luminance(color) {
  return channels(color).map(channel => {
    const value = channel / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  }).reduce((sum, channel, i) => sum + channel * [0.2126, 0.7152, 0.0722][i], 0);
}

function mark(name, glyph) {
  const values = palettes[name]?.split(" ");
  const [ink, accent] = values ? [values[0], values[4]] : extraPalettes[name];
  assert.match(ink, /^[0-9a-f]{6}$/);
  assert.match(accent, /^[0-9a-f]{6}$/);
  const highlight = mix(accent, "ffffff", 0.34);
  const base = mix(accent, ink, 0.14);
  assert.ok((luminance(base) + 0.05) / (luminance(ink) + 0.05) >= 5, `${name} foreground contrast`);
  const gradient = `${name}-tile`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="${gradient}" x1="6" y1="3" x2="53" y2="62" gradientUnits="userSpaceOnUse">
      <stop stop-color="#${highlight}"/>
      <stop offset=".52" stop-color="#${accent}"/>
      <stop offset="1" stop-color="#${base}"/>
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="60" height="60" rx="15" fill="url(#${gradient})"/>
  <rect x="3" y="3" width="58" height="58" rx="14" fill="none" stroke="#fff" stroke-opacity=".33"/>
  <g color="#${ink}" fill="none" stroke="currentColor" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round">
    ${glyph.join("\n    ")}
  </g>
</svg>
`;
}

const args = process.argv.slice(2);
assert.ok(args.length === 0 || (args.length === 1 && args[0] === "--check"), "Usage: node marks/generate.mjs [--check]");
assert.deepEqual(Object.keys(symbols).sort(), [...Object.keys(palettes), ...Object.keys(extraPalettes)].sort());
assert.equal(new Set(Object.values(symbols).map(glyph => glyph.join("\n"))).size, Object.keys(symbols).length);
for (const [name, glyph] of Object.entries(symbols)) {
  const output = new URL(`${name}.svg`, import.meta.url);
  const content = mark(name, glyph);
  if (args.length) {
    assert.equal(readFileSync(output, "utf8").replace(/\r\n/g, "\n"), content, `Regenerate ${name}.svg`);
  } else {
    writeFileSync(output, content);
  }
}
assert.deepEqual(readdirSync(new URL(".", import.meta.url)).filter(file => file.endsWith(".svg")).sort(),
  Object.keys(symbols).map(name => `${name}.svg`).sort());
console.log(`Verified ${Object.keys(symbols).length} Wiz product marks and foreground contrast.`);

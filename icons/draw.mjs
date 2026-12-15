// Wiz Sunset uses a 32-unit square. Helpers return only the artwork so that
// npm, the native renderer and exported ICO files share identical geometry.
const colors = {
  ink: '213960', night: '14294A', blue: '427AED', sky: '73C6FF', ice: 'D7F2FF',
  teal: '16ACAB', mint: '6BE4BD', pine: '107676', green: '31B879', lime: 'B5E980',
  orange: 'F78943', amber: 'FFBE41', sun: 'FFE375', coral: 'FA645B', red: 'D63F56',
  pink: 'FF9FA3', cream: 'FFF3D6', paper: 'F7FBFF', steel: '839DBD', mist: 'C0D4E9',
};
function color(key) {
  if (/^#[0-9a-f]{6}$/i.test(key) || key === 'none') return key;
  if (!Object.hasOwn(colors, key)) throw new Error('Undefined color ' + key);
  return '#' + colors[key];
}
export const r = (x, y, w, h, radius, fill) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${radius}" fill="${color(fill)}"/>`;
export const c = (cx, cy, radius, fill) =>
  `<circle cx="${cx}" cy="${cy}" r="${radius}" fill="${color(fill)}"/>`;
export const p = (d, fill) => `<path fill="${color(fill)}" d="${d}"/>`;
export const s = (d, stroke, width = 2.6) =>
  `<path d="${d}" fill="none" stroke="${color(stroke)}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"/>`;
export const g = (transform, body) => `<g transform="${transform}">${body}</g>`;
export const poly = (points, fill) => `<polygon points="${points}" fill="${color(fill)}"/>`;

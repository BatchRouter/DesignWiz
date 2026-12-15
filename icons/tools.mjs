import { r, p, c, s, g, poly } from './draw.mjs';

// The same bezels, lenses and handles recur across the administrative tools.
const pane = (color = 'blue', body = 'ice') =>
  r(2, 4, 28, 24, 5, color) + r(4, 10, 24, 16, 3, body) +
  c(6, 7, 1, 'paper') + c(9, 7, 1, 'paper');
const lens = (a, b) => s('M21 21L28 28', a, 5) + c(13.5, 13.5, 11.5, a) +
  c(13.5, 13.5, 8, b);
const check = s('M16 23L20 26L26 19', 'paper', 2.4);
const dial = (fill, rim) => c(16, 16, 14, rim) + c(16, 16, 11, fill);
const bolt = (color) => p('M17 3Q19 2 19 5L18 13H25Q27 13 25 16L15 29Q13 31 13 28L14 19H7Q5 19 7 16Z', color);
const terminal = () => r(2, 5, 28, 22, 5, 'ink') + s('M7 11L12 16L7 21', 'mint', 3);
const disc = (x, y) => c(x, y, 9, 'ink') + c(x, y, 6, 'sky') + c(x, y, 2, 'paper');
const cube = (x, y) => g(`translate(${x} ${y})`,
  p('M0 3L6 0L12 3L6 6Z','mint') + p('M0 3L6 6V13L0 10Z','teal') + p('M6 6L12 3V10L6 13Z','pine'));
const spark = p('M21 1Q22 9 29 10Q22 11 21 18Q20 11 13 10Q20 9 21 1', 'sun');
const avatar = (x, y, color) => g(`translate(${x} ${y})`,
  c(0, 0, 5, color) + p('M-8 14Q-8 6 0 6T8 14Q8 16 6 16H-6Q-8 16 -8 14', color));

export default {
  'task-manager': pane('blue', 'ink') + s('M6 19H10L13 13L17 23L21 16L23 19H26', 'mint', 2.5),
  registry: cube(3, 10) + cube(16, 2) + cube(16, 17) + r(5, 3, 5, 5, 1.4, 'amber'),
  'control-panel': r(2, 4, 28, 24, 5, 'blue') + s('M7 11H25M7 21H25', 'ice', 2.8) +
    c(12, 11, 4, 'mint') + c(20, 21, 4, 'sun'),
  run: pane('teal', 'ice') + r(6, 14, 17, 7, 2, 'ink') +
    s('M9 17.5H14', 'paper', 1.7) + c(23, 22, 8, 'blue') + p('M21 18L27 22L21 26Z', 'paper'),
  'remote-desktop': r(2, 3, 23, 18, 4, 'blue') + r(5, 6, 17, 11, 2, 'ice') +
    r(9, 11, 21, 17, 4, 'ink') + s('M13 20H26M22 16L26 20L22 24', 'mint', 2.6),
  backup: p('M8 26A7 7 0 0 1 7 12A10 10 0 0 1 26 14A6 6 0 0 1 25 26Z', 'sky') +
    c(17, 19, 10, 'blue') + s('M12 19L17 14L22 19M17 15V24', 'paper', 2.8),
  'windows-tools': s('M10 10V7Q10 5 12 5H20Q22 5 22 7V10', 'steel', 3.5) +
    r(2, 9, 28, 19, 4, 'red') + r(2, 9, 28, 10, 3, 'coral') +
    r(7, 16, 5, 6, 1.5, 'sun') + r(20, 16, 5, 6, 1.5, 'sun'),
  'event-viewer': r(4, 3, 21, 27, 4, 'ink') + r(7, 6, 15, 21, 2, 'ice') +
    s('M10 11H19M10 16H17M10 21H13','steel',2) + c(22, 21, 8, 'orange') +
    s('M22 17V21','paper',2.6) + c(22, 25, 1.3, 'paper'),
  'task-scheduler': dial('ice', 'blue') + s('M16 8V16L11 19', 'ink', 3) + c(21, 22, 9, 'green') + check,
  services: r(3, 3, 26, 12, 4, 'teal') + r(3, 17, 26, 12, 4, 'blue') +
    c(9, 9, 2, 'sun') + c(9, 23, 2, 'mint') + s('M16 9H23M16 23H23','paper',2.6),
  'disk-management': r(2, 5, 28, 22, 5, 'ink') + r(5, 8, 9, 10, 2, 'teal') +
    r(16, 8, 11, 10, 2, 'sky') + s('M6 22H18','mist',2.2) + c(25, 22, 1.6, 'mint'),
  'disk-cleanup': disc(12, 13) + s('M27 5L18 19', 'orange', 4) +
    p('M3 25Q13 24 14 17L22 20L21 28Q10 31 3 25','amber') + s('M15 16L22 19', 'coral', 4),
  defragment: r(2, 3, 28, 26, 5, 'ink') +
    ['blue','mint','sun','mint','sky','mint','sky','sky','mint'].map((color, i) =>
      r(5 + i % 3 * 8, 6 + Math.floor(i / 3) * 7, 6, 5.5, 1.3, color)).join(''),
  'device-manager': r(4, 3, 21, 25, 4, 'teal') + r(7, 6, 9, 9, 2, 'mint') +
    s('M8 20H13M8 24H11M20 7V12','ice',2) + disc(21, 21),
  'resource-monitor': dial('ink','teal') + s('M8 19A9 9 0 0 1 22 10', 'mint', 3) +
    s('M16 18L24 12','amber',3) + c(16,18,3,'paper'),
  'system-info': pane('ink','sky') + c(16, 18, 10, 'blue') + c(16, 13, 1.7, 'paper') +
    s('M15 17H16V23M14 23H18','paper',2.6),
  firewall: r(2, 11, 28, 17, 4, 'red') + s('M3 19H29M10 12V18M21 20V27','pink',2) +
    p('M17 2Q26 10 19 17Q10 20 9 12L12 7L14 10Q17 8 17 2','orange') +
    p('M16 9Q22 17 15 17Q11 16 16 9', 'sun'),
  update: dial('blue','sky') + s('M9 15A7 7 0 0 1 21 11M23 17A7 7 0 0 1 11 21','paper',2.6) +
    p('M16 13L23 7V14Z M16 19L9 25V18Z','paper'),
  'user-accounts': avatar(11, 9, 'blue') + avatar(21, 12, 'teal') + c(21, 12, 5, 'sun'),
  search: lens('blue','ice') + s('M9 14Q9 9 14 9', 'sky', 2.6),
  fonts: r(3, 3, 26, 26, 6, 'teal') + s('M8 23L15 9H17L24 23M12 18H20', 'paper', 3.6),
  'character-map': r(2, 3, 28, 26, 5, 'ink') + r(5, 6, 10, 9, 2, 'sun') +
    r(17, 6, 10, 9, 2, 'sky') + r(5, 17, 10, 9, 2, 'mint') +
    s('M8 10.5H12M10 8.5V12.5M20 9L24 12M20 12L24 9M8 21.5H12', 'ink', 1.7) + c(22, 21.5, 3, 'coral'),
  magnifier: lens('ink','mint') + s('M9 13.5H18M13.5 9V18', 'pine', 2.8),
  narrator: r(2, 4, 28, 21, 6, 'blue') + p('M7 24V30L16 24Z','blue') +
    s('M7 14V16M11.5 11V19M16 8V22M20.5 10V20M25 14V16','ice',2.6),
  'windows-terminal-linux': terminal() + c(22, 17, 6, 'amber') +
    p('M18 18L22 14L26 18L22 20Z','orange') + c(22, 17, 1.7, 'cream'),
  'visual-studio': r(2, 4, 28, 24, 6, 'blue') + s('M10 11L6 16L10 21M22 11L26 16L22 21','paper',2.6) +
    s('M18 9L14 23','mint',3),
  'vs-code': r(5, 3, 22, 26, 5, 'sky') + r(2, 8, 28, 18, 5, 'blue') +
    s('M12 12L7 17L12 22M20 12L25 17L20 22','paper',3),
  'power-automate': r(2, 5, 28, 22, 6, 'sky') + r(2, 11, 28, 16, 5, 'blue') + bolt('sun'),
  'dev-home': p('M3 13L14 3Q16 1 18 3L29 13V25Q29 29 25 29H7Q3 29 3 25Z','teal') +
    s('M12 14L7 19L12 24M20 14L25 19L20 24','paper',2.7),
  'click-to-do': c(15, 16, 13, 'blue') + spark +
    p('M7 10L25 19L18 21L21 27L17 29L14 22L9 27Z','paper'),
  sandbox: p('M3 9L16 2L29 9L16 16Z','mint') + p('M3 9L16 16V30L3 22Z','teal') +
    p('M16 16L29 9V22L16 30Z','blue') + poly('10,9 16,6 22,9 16,12','pine'),
  'print-management': r(7, 3, 18, 13, 2, 'mist') + r(2, 9, 28, 15, 4, 'ink') +
    r(6, 16, 20, 13, 2, 'paper') + s('M10 21H22M10 25H16','teal',2.2) + c(25, 13, 1.5, 'mint'),
  'computer-management': r(2, 4, 28, 20, 4, 'ink') + r(5, 7, 22, 14, 2, 'sky') +
    r(9, 26, 14, 3, 1.5, 'steel') + s('M9 11H23M9 17H23','ink',1.8) +
    c(13, 11, 2.7, 'paper') + c(20, 17, 2.7, 'sun'),
  recovery: c(16, 16, 14, 'coral') + c(16, 16, 10, 'cream') +
    s('M16 10V22M10 16H22','red',4.5),
  diagnostics: pane('ink','mint') + s('M9 14L13 18L9 22M17 22H22','pine',2.8),
  encryption: r(3, 3, 21, 26, 4, 'blue') + s('M8 9H18M8 14H12M8 19H10','ice',2.4) +
    s('M17 20V16A5 5 0 0 1 27 16V20','ink',3) + r(14, 17, 16, 13, 3, 'amber') +
    s('M22 22V25','ink',3),
  power: c(16, 16, 14, 'ink') + bolt('sun'),
  personalization: r(2, 4, 28, 23, 5, 'teal') + r(5, 7, 22, 17, 3, 'ice') + c(11, 13, 4, 'amber') +
    g('rotate(38 21 17)', r(18, 4, 6, 20, 2, 'coral') + p('M18 23H24L21 30Z','ink')),
  language: r(2, 3, 21, 20, 5, 'blue') + s('M6 17L11 8L16 17M9 14H13','paper',2.5) +
    c(21, 21, 9, 'teal') + s('M15 21H27M21 14Q15 21 21 28Q27 21 21 14','ice',1.8),
  clipboard: r(5, 4, 22, 26, 4, 'orange') + r(8, 7, 16, 20, 2, 'cream') +
    r(10, 2, 12, 7, 2.5, 'ink') + s('M11 15H21M11 20H18','steel',2.4),
  notifications: c(16, 25, 5, 'orange') +
    p('M5 24Q2 24 5 20Q7 18 7 13A9 9 0 0 1 25 13Q25 18 27 20Q30 24 27 24Z','amber') +
    c(24, 8, 6, 'coral') + c(24, 8, 2, 'paper'),
  app: pane('blue','ice') + r(7, 13, 7, 10, 2, 'teal') + r(16, 13, 9, 4, 1.5, 'orange') +
    r(16, 19, 9, 4, 1.5, 'sky'),
  widgets: r(3, 3, 12, 15, 3, 'blue') + r(17, 3, 12, 9, 3, 'amber') +
    r(3, 20, 12, 9, 3, 'coral') + r(17, 14, 12, 15, 3, 'teal'),
};

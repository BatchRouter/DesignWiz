import { r, c, p, s, g } from './draw.mjs';

// Desktop workspaces, automation and productivity tools.
export default {
  trello:
    r(2, 2, 28, 28, 6, '#2366C0') + r(2, 2, 28, 21, 6, 'blue') +
    r(6, 6, 8.5, 19.5, 2.2, 'paper') + r(17.5, 6, 8.5, 13, 2.2, 'ice'),

  'google-meet':
    p('m18 13 10-6a1 1 0 0 1 1.5 1v16A1 1 0 0 1 28 25l-10-6Z', 'green') +
    p('M2 11 8 5h12a3 3 0 0 1 3 3v16a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3Z', 'blue') +
    p('M2 11 8 5h12a3 3 0 0 1 3 3v3Z', 'sun') + p('M2 11 8 5v6Z', 'coral') +
    p('M8 21h9v-8l6-3v14a3 3 0 0 1-3 3H8Z', 'green') +
    r(8, 11, 9, 10, 1, 'paper'),

  'proton-mail':
    p('M2 8a3 3 0 0 1 5-2l9 7 9-7a3 3 0 0 1 5 2v16a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3Z', '#7344DC') +
    p('m2 8 14 10 14-10v6L16 24 2 14Z', '#B396FF') +
    p('m2 8 14 10-4 3L2 14Z', 'mint'),

  'pdf-xchange':
    p('M6 2h13l7 7v18a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3Z', 'red') +
    p('M6 2h13l7 7v11L3 26V5a3 3 0 0 1 3-3Z', 'coral') +
    p('M19 2v7h7Z', 'pink') +
    s('M8 8h6M8 13h8m-8 5h4', 'paper', 2.4) +
    c(22, 22, 8, 'blue') + s('m19 19 6 6m0-6-6 6', 'paper', 2.8),

  ollama:
    r(2, 2, 28, 28, 7, 'night') +
    p('M7 25V10C7-1 13 4 13 12h6c0-8 6-13 6-2v15L17 28Z', 'paper') +
    r(7, 14, 18, 13, 6, 'mist') + c(11, 18, 1.6, 'ink') + c(21, 18, 1.6, 'ink') +
    r(11, 20, 10, 6, 3, 'paper') + s('M14 22h4m-2 0v2', 'ink', 1.6),

  gemini:
    r(2, 2, 28, 28, 7, '#24327A') +
    p('M16 3C17 12 20 15 29 16 20 17 17 20 16 29 15 20 12 17 3 16 12 15 15 12 16 3Z', 'sky') +
    p('M16 3C17 12 20 15 29 16L16 17 3 16C12 15 15 12 16 3Z', '#C7A5FF') +
    p('M16 3C17 12 20 15 29 16L16 17Z', 'pink'),

  'github-actions':
    r(2, 2, 28, 28, 7, 'night') +
    s('M9 10v10a3 3 0 0 0 3 3h10M9 10h13', 'sky', 2.4) +
    c(9, 10, 4.5, 'mint') + c(23, 10, 4.5, 'green') + c(23, 23, 4.5, 'amber') +
    p('m8 7.6 3.4 2.4L8 12.4Z', 'ink') + s('m21 10 1.6 1.6 2.5-3', 'paper', 1.6) +
    r(22.2, 20.5, 1.6, 5, .8, 'night'),

  'microsoft-loop':
    g('rotate(-20 16 16)', r(3, 6, 26, 20, 8, 'mint') + r(9, 11, 14, 10, 4, 'paper') +
      p('M16 6h5a8 8 0 0 1 8 8v4a8 8 0 0 1-8 8h-5v-5h3a4 4 0 0 0 4-4v-2a4 4 0 0 0-4-4h-3Z', '#7466F3') +
      r(12.5, 3.5, 7, 9, 3, 'teal')),
};

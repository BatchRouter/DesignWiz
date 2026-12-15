import { c, p, poly, r, s } from './draw.mjs';

// The tab sits behind the folder face so the silhouette survives at 20 px.
function folder(back, front, shade, mark = '') {
  return p('M2 8a3 3 0 0 1 3-3h6.1c1.1 0 1.8.4 2.5 1.2L16 9h11a3 3 0 0 1 3 3v12a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3Z', back)
    + r(2, 10, 28, 17, 3, front)
    + p('M2 23h28v1a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3Z', shade)
    + mark;
}

// The return shape under the fold adds a shadow without hairline detail.
function page(color, fold, shadow, mark = '') {
  return p('M8 3h12l7 7v16a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3V6a3 3 0 0 1 3-3Z', shadow)
    + p('M8 3h12l7 7v14a3 3 0 0 1-3 3H8a3 3 0 0 1-3-3V6a3 3 0 0 1 3-3Z', color)
    + p('M20 3l7 7h-5a2 2 0 0 1-2-2Z', fold)
    + mark;
}

const star = '17,11 19,15 24,16 20.6,19.4 21.3,24 17,21.8 12.7,24 13.4,19.4 10,16 15,15';

export default {
  folder: folder('amber', 'sun', 'amber', r(6, 14, 8, 2, 1, 'cream')),
  'folder-open':
    p('M2 8a3 3 0 0 1 3-3h6l4 4h11a3 3 0 0 1 3 3v12H4a2 2 0 0 1-2-2Z', 'orange')
    + r(5, 10, 19, 9, 2, 'cream')
    + r(7, 12, 8, 1.5, 0.75, 'amber')
    + p('M6.2 15h22.5a1.6 1.6 0 0 1 1.4 2.2l-3.8 8a3 3 0 0 1-2.7 1.8H4.4a2.1 2.1 0 0 1-2-2.6l1.5-7.5a2.4 2.4 0 0 1 2.3-1.9Z', 'sun')
    + p('M2.6 24h24.3l-.6 1.2a3 3 0 0 1-2.7 1.8H4.4a2.1 2.1 0 0 1-2-2.6Z', 'amber'),
  'folder-home': folder('orange', 'amber', 'orange',
    p('M9 17.5 15.3 12a2.4 2.4 0 0 1 3.2 0l6.3 5.5a1 1 0 0 1-.7 1.7H23v5a2 2 0 0 1-2 2h-8.5a2 2 0 0 1-2-2v-5H9.7a1 1 0 0 1-.7-1.7Z', 'night')
    + r(15.3, 20, 3.5, 6, 1.2, 'ice')),
  'folder-user': folder('pine', 'mint', 'teal',
    c(18, 15, 3.8, 'ink')
    + p('M10 24a8 7.5 0 0 1 16 0c0 .9-.8 1.7-1.7 1.7H11.7c-.9 0-1.7-.8-1.7-1.7Z', 'ink')
    + c(16.8, 14, 1, 'sky')),
  'folder-desktop': folder('blue', 'sky', 'blue',
    r(8.5, 12, 17, 10.5, 2, 'night')
    + r(11, 14, 12, 5.8, 0.8, 'ice')
    + p('M16 21h2v3h3a1 1 0 0 1 0 2h-8a1 1 0 1 1 0-2h3Z', 'night')),
  'folder-documents': folder('amber', 'cream', 'amber',
    r(9, 11.5, 11, 13, 1.5, 'steel')
    + r(13, 10, 11, 15.5, 1.5, 'ink')
    + r(15.7, 14, 5.8, 1.8, 0.9, 'ice')
    + r(15.7, 18, 5.8, 1.8, 0.9, 'ice')
    + r(15.7, 22, 3.5, 1.8, 0.9, 'sky')),
  'folder-downloads': folder('pine', 'teal', 'pine',
    r(9, 22, 15, 2, 1, 'mint')
    + p('M15 12.5a1.5 1.5 0 0 1 3 0V17l1.8-1.8a1.4 1.4 0 1 1 2 2l-4.3 4a1.5 1.5 0 0 1-2 0l-4.3-4a1.4 1.4 0 1 1 2-2L15 17Z', 'paper')),
  'folder-pictures': folder('teal', 'ice', 'sky',
    r(9, 11.5, 17, 13, 2, 'ink')
    + c(20.8, 15.5, 1.8, 'sun')
    + p('m11 22 4.7-5 3.2 3.1 2-1.9 3.1 3.8v.4H11Z', 'mint')),
  'folder-music': folder('red', 'pink', 'coral',
    p('M15 14c0-.7.4-1.2 1.1-1.4l7.2-2a1.3 1.3 0 0 1 1.7 1.3v8.5a3 2.7 0 1 1-2.8-2.8v-3.8L17.8 15v7.5a3 2.7 0 1 1-2.8-2.8Z', 'night')
    + r(7, 14, 4, 2, 1, 'cream')
    + r(7, 18, 3, 2, 1, 'cream')),
  'folder-videos': folder('blue', 'sky', 'blue',
    r(8, 11, 18, 14.5, 3, 'night')
    + r(10, 13, 2, 2, 0.6, 'ice') + r(10, 21.5, 2, 2, 0.6, 'ice')
    + r(22, 13, 2, 2, 0.6, 'ice') + r(22, 21.5, 2, 2, 0.6, 'ice')
    + poly('15,14.4 21,18.3 15,22.2', 'sun')),
  'folder-cloud': folder('blue', 'ice', 'sky',
    p('M11 24a4.5 4.5 0 0 1-.7-9 5.3 5.3 0 0 1 10.4-1.2 5.2 5.2 0 1 1 .8 10.2Z', 'blue')
    + p('M11 21h3.5a1 1 0 1 0 0-2H11a1 1 0 0 0 0 2Z', 'ice')),
  'folder-network': folder('pine', 'mint', 'teal',
    p('M9 19h15v2H9Zm6.5-4h2v4h-2Z', 'ink')
    + r(13, 11, 7, 5, 1.1, 'ink')
    + r(7, 20, 6, 4, 1.1, 'ink')
    + r(20, 20, 6, 4, 1.1, 'ink')
    + r(15, 12.5, 3, 2, 0.7, 'ice')),
  'folder-favorites': folder('red', 'coral', 'red',
    poly(star, 'cream')
    + c(24.5, 12.5, 1.5, 'sun')),
  'folder-library': folder('amber', 'cream', 'orange',
    r(8, 11, 4.2, 13, 1, 'teal')
    + r(13.5, 12.5, 4.2, 11.5, 1, 'blue')
    + p('m19 13 3.3-1.2a.9.9 0 0 1 1.1.5l4.3 10.4a.9.9 0 0 1-.5 1.2l-3.3 1.1a.9.9 0 0 1-1.1-.5l-4.4-10.4a.9.9 0 0 1 .6-1.1Z', 'coral')
    + r(8, 15, 4.2, 2, 0.7, 'mint')),
  'folder-objects': folder('blue', 'ice', 'sky',
    poly('17,10.5 24.7,14.8 17,19.2 9.3,14.8', 'sky')
    + poly('9.3,14.8 17,19.2 17,26 9.3,21.8', 'blue')
    + poly('17,19.2 24.7,14.8 24.7,21.8 17,26', 'ink')),
  'folder-search': folder('orange', 'sun', 'amber',
    s('m20 20 4.2 4.2', 'night', 3.3)
    + c(16, 16, 6, 'night')
    + c(16, 16, 3.4, 'ice')
    + c(15, 15, 1, 'paper')),
  'folder-shared': folder('pine', 'teal', 'pine',
    s('m12 18 9-5m-9 5 9 5', 'cream', 2.6)
    + c(11, 18, 3, 'night')
    + c(22, 12.5, 3, 'night')
    + c(22, 23.5, 3, 'night')
    + c(11, 17.2, 0.9, 'mint')),
  'folder-public': folder('blue', 'sky', 'blue',
    c(17, 18.5, 7, 'night')
    + s('M11 18.5h12m-6-5c-1.7 1.3-2.3 3.2-2.3 5s.6 3.7 2.3 5c1.7-1.3 2.3-3.2 2.3-5s-.6-3.7-2.3-5Z', 'ice', 1.4)),
  'folder-locked': folder('orange', 'amber', 'orange',
    s('M13.5 18v-2.8a3.5 3.5 0 0 1 7 0V18', 'night', 2.7)
    + r(10.5, 17, 13, 9, 2, 'night')
    + p('M17 19.5a1.5 1.5 0 0 1 .8 2.8v1a.8.8 0 1 1-1.6 0v-1a1.5 1.5 0 0 1 .8-2.8Z', 'sun')),
  'folder-archive': folder('orange', 'cream', 'amber',
    r(9, 15, 16, 10.5, 2, 'orange')
    + r(8, 11.5, 18, 5.5, 1.5, 'ink')
    + r(14.5, 19.5, 5, 2, 1, 'cream')),
  'folder-code': folder('pine', 'mint', 'teal',
    s('m12.2 14.4-4.3 3.8 4.3 3.8m9.6-7.6 4.3 3.8-4.3 3.8m-3.3-9.5-3 11.4', 'night', 2.5)),
  'folder-temp': folder('orange', 'cream', 'amber',
    p('M11.5 11h11a1.4 1.4 0 0 1 0 2.8c0 2.8-1.3 4-3 5.2 1.7 1.2 3 2.4 3 5.2a1.4 1.4 0 0 1 0 2.8h-11a1.4 1.4 0 1 1 0-2.8c0-2.8 1.3-4 3-5.2-1.7-1.2-3-2.4-3-5.2a1.4 1.4 0 1 1 0-2.8Z', 'ink')
    + p('M13.7 14.5H20.3c-.3 1.5-1.7 2.6-3.3 3.4-1.6-.8-3-1.9-3.3-3.4Zm.2 9.7c.5-1.3 1.5-2.2 3.1-2.9 1.6.7 2.6 1.6 3.1 2.9Z', 'sun')),
  'folder-apps': folder('blue', 'sky', 'blue',
    r(10, 11.5, 6, 6, 1.2, 'night')
    + r(18, 11.5, 6, 6, 1.2, 'ice')
    + r(10, 19.5, 6, 6, 1.2, 'ice')
    + r(18, 19.5, 6, 6, 1.2, 'night')),
  'folder-games': folder('red', 'coral', 'red',
    p('M13 13h8c3 0 4.2 2.7 5.3 7l.3 1.5c.6 2.7-1.9 4.1-3.8 2.2l-2.6-2.4h-6.4l-2.6 2.4c-1.9 1.9-4.4.5-3.8-2.2l.3-1.5c1.1-4.3 2.3-7 5.3-7Z', 'night')
    + s('M10.8 17.5h5m-2.5-2.5v5', 'ice', 1.8)
    + c(22.8, 17, 1.4, 'mint') + c(20, 19, 1.2, 'sun')),
  'folder-backup': folder('pine', 'mint', 'teal',
    s('M23.7 17a6.8 6.8 0 1 0-1.2 6.1', 'night', 2.7)
    + poly('18,17.4 25,12.4 25,19', 'night')
    + s('M17 15.5v3.7l-2 1.7', 'pine', 1.8)),
  file: page('paper', 'sky', 'steel',
    r(9, 14, 13, 2.2, 1.1, 'mist') + r(9, 19, 9, 2.2, 1.1, 'mist')),
  'file-text': page('ice', 'sky', 'steel',
    r(9, 11, 7, 2, 1, 'blue') + r(9, 15, 14, 2, 1, 'ink')
    + r(9, 19, 14, 2, 1, 'ink') + r(9, 23, 10, 2, 1, 'ink')),
  'file-document': page('blue', 'sky', 'ink',
    r(8, 12, 16, 12.5, 2, 'paper')
    + r(11, 15, 10, 1.7, 0.85, 'blue')
    + r(11, 18.5, 6, 1.7, 0.85, 'blue')
    + r(11, 22, 8, 1.4, 0.7, 'mist')),
  'file-pdf': page('cream', 'pink', 'coral',
    r(3, 13, 26, 13, 3, 'red')
    + s('M8 23c4-2.5 7.9-6 7.9-7.3 0-1.6-2-1.5-2 .2 0 2.9 3.9 6.7 7.9 6.7 2.7 0 2.2-2.4-.1-2.4-3.7 0-9 1.9-13.2 3.4', 'cream', 1.7)),
  'file-spreadsheet': page('mint', 'ice', 'pine',
    r(7, 12, 18, 13, 1.4, 'pine')
    + r(9, 16.5, 14, 6.5, 0.7, 'paper')
    + r(13, 16, 1.8, 8, 0.8, 'pine')
    + r(18.5, 16, 1.8, 8, 0.8, 'pine')
    + r(8.5, 19, 15, 1.7, 0.8, 'pine')),
  'file-presentation': page('amber', 'cream', 'orange',
    r(8, 12, 16, 10, 1.5, 'night')
    + r(10.5, 14, 11, 6, 0.7, 'cream')
    + c(16, 17, 2.2, 'coral')
    + s('M16 22v2.8m-3 0h6', 'night', 1.6)),
  'file-image': page('sky', 'ice', 'blue',
    r(3, 12, 26, 14, 2.7, 'ink')
    + c(22.5, 16.8, 2, 'sun')
    + p('m5.4 24 6.3-7 4.2 4.3 3.2-2.5 7.5 5.2Z', 'mint')),
  'file-audio': page('pink', 'cream', 'red',
    r(7.5, 16, 2.2, 5, 1.1, 'night') + r(11.5, 12.5, 2.2, 12, 1.1, 'night')
    + r(15.5, 10.5, 2.2, 16, 1.1, 'night') + r(19.5, 14, 2.2, 9, 1.1, 'night')
    + r(23.5, 16, 2.2, 5, 1.1, 'night')),
  'file-video': page('blue', 'ice', 'ink',
    r(3, 12, 26, 14, 2.7, 'night')
    + r(5, 14, 2, 3, 0.7, 'sky') + r(5, 21, 2, 3, 0.7, 'sky')
    + r(25, 14, 2, 3, 0.7, 'sky') + r(25, 21, 2, 3, 0.7, 'sky')
    + poly('13,14.3 21,19 13,23.7', 'sun')),
  'file-archive': page('sun', 'cream', 'orange',
    p('M13 4h4v4h-4Zm3 4h4v4h-4Zm-3 4h4v4h-4Zm3 4h4v4h-4Z', 'ink')
    + r(12.5, 19, 6.7, 7, 1.6, 'ink')
    + r(14.4, 22.2, 2.9, 1.6, 0.8, 'cream')),
  'file-shortcut': page('ice', 'sky', 'blue',
    r(5, 15, 23, 14, 3, 'blue')
    + s('M11 25v-2.1a3 3 0 0 1 3-3h8.5m-3.5-3.3 3.5 3.3-3.5 3.3', 'paper', 2.2)),
  'file-code': page('#335581', 'sky', 'steel',
    s('m12 14-4 4 4 4m8-8 4 4-4 4m-2.5-9-3 10', 'mint', 2.1)),
  'file-html': page('orange', 'cream', 'red',
    p('M8 12h16l-1.5 12L16 27l-6.5-3Z', 'night')
    + s('m14.1 16-2.1 2.2 2.1 2.2m3.8-4.4 2.1 2.2-2.1 2.2', 'cream', 1.5)),
  'file-css': page('sky', 'ice', 'blue',
    r(8, 12, 16, 14, 2, 'ink')
    + s('m11 16 5-2 5 2-5 2.1Zm.2 3 4.8 2 4.8-2m-9.6 3 4.8 2 4.8-2', 'ice', 1.35)),
  'file-json': page('teal', 'mint', 'pine',
    s('M13 11h-1c-1.7 0-2.2 1-2.2 2.7v2.2c0 1.2-.5 2-1.8 2.1 1.3.1 1.8.9 1.8 2.1v2.2c0 1.7.5 2.7 2.2 2.7h1m6-14h1c1.7 0 2.2 1 2.2 2.7v2.2c0 1.2.5 2 1.8 2.1-1.3.1-1.8.9-1.8 2.1v2.2c0 1.7-.5 2.7-2.2 2.7h-1', 'night', 2.1)
    + c(16, 18, 1.5, 'cream')),
  'file-terminal': page('steel', 'mist', 'ink',
    r(3, 12, 26, 14, 2.7, 'night')
    + s('m7.5 16 3.6 3-3.6 3m7.8 0h7', 'mint', 2.1)),
  'file-font': page('pink', 'cream', 'red',
    p('M8.2 23.5h1.7l5.2-12.4h2.4l5.3 12.4h1.5v2H18v-2h1.7l-1.1-2.7h-5.8l-1.1 2.7h1.6v2H8.2Zm5.3-4.6h4.4l-2.2-5.4Z', 'night')),
  'file-installer': page('cream', 'sun', 'orange',
    p('m7.4 19 8.6-4 8.6 4-8.6 4Z', 'sun')
    + p('m7.4 19 8.6 4v6l-8.6-4Zm8.6 4 8.6-4v6l-8.6 4Z', 'orange')
    + poly('16,23 24.6,19 24.6,25 16,29', 'coral')
    + s('M16 10v9m-3-3 3 3 3-3', 'ink', 2.4)),
  'file-executable': page('blue', 'sky', 'ink',
    p('M17.5 9 9 19h6l-1 7 10-11h-6Z', 'sun')
    + r(8, 12, 5, 1.6, 0.8, 'ice')
    + r(20, 23, 4.5, 1.6, 0.8, 'ice')),
  'file-disk-image': page('ice', 'sky', 'steel',
    c(18.8, 20.7, 9.1, 'ink')
    + c(18.8, 20.7, 7.2, 'sky')
    + p('M13.1 16.4a7.3 7.3 0 0 1 5.7-2.9v5.3a1.9 1.9 0 0 0-1.5.7Z', 'paper')
    + p('M24.5 25a7.3 7.3 0 0 1-5.7 2.9v-5.3a1.9 1.9 0 0 0 1.5-.7Z', 'mint')
    + c(18.8, 20.7, 2.1, 'ink')),
  'file-database': page('mint', 'ice', 'pine',
    p('M8 16c0-2 3.6-3.7 8-3.7s8 1.7 8 3.7v8c0 2-3.6 3.7-8 3.7s-8-1.7-8-3.7Z', 'pine')
    + p('M8 16c0-2 3.6-3.7 8-3.7s8 1.7 8 3.7-3.6 3.7-8 3.7S8 18 8 16Z', 'ice')
    + s('M9 21c1.2 1.5 4 2.2 7 2.2 3 0 5.8-.7 7-2.2', 'mint', 1.4)),
  'file-config': page('steel', 'ice', 'ink',
    r(8.2, 12, 15.6, 13.8, 2, 'night')
    + s('M11 15h10m-10 4h10m-10 4h10', 'mist', 1.5)
    + c(14, 15, 1.6, 'sun') + c(18.5, 19, 1.6, 'mint') + c(14, 23, 1.6, 'sky')),
  'file-certificate': page('cream', 'sun', 'orange',
    r(9, 11, 8, 2, 1, 'orange') + r(9, 15, 5.5, 2, 1, 'amber')
    + poly('17,21 22,22 20.7,29.3 18.6,27.6 16.1,29', 'red')
    + poly('22,21 26.4,21 28.5,28.5 25.8,27.7 24,29.7', 'coral')
    + c(22, 19, 5.5, 'orange') + c(22, 19, 3, 'sun')),
  'file-calendar': page('ice', 'sky', 'blue',
    r(7, 13, 18, 13, 2, 'ink')
    + r(9, 17.5, 14, 6.5, 0.8, 'paper')
    + s('M12 12v3m8-3v3', 'coral', 2)
    + r(12, 19, 3, 3, 0.7, 'blue') + r(17, 19, 3, 3, 0.7, 'teal')),
  'file-vector': page('teal', 'mint', 'pine',
    s('M9 24c1-10 7-10 14-10M9 24l14-10', 'night', 1.65)
    + r(7.2, 22.2, 3.6, 3.6, 0.7, 'cream')
    + r(21.2, 12.2, 3.6, 3.6, 0.7, 'cream')
    + c(11, 17, 1.3, 'night') + c(16, 15.3, 1.3, 'night')),
};

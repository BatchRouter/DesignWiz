//! Colors and sizes, made from `tokens.json` by `tokens.mjs`. Change them there.

pub const SPACE: [f32; 9] = [4.0, 8.0, 12.0, 16.0, 20.0, 24.0, 32.0, 40.0, 48.0];
pub const CAPTION: f32 = 12.0;
pub const BODY: f32 = 14.0;
pub const TITLE: f32 = 16.0;
pub const PAGE: f32 = 19.0;
pub const CONTROL_HEIGHT: f32 = 32.0;
pub const CONTROL_MARK: f32 = 18.0;
pub const CONTROL_SWITCH_WIDTH: f32 = 34.0;
pub const CONTROL_SLIDER_RAIL: f32 = 6.0;
pub const CONTROL_SLIDER_KNOB: f32 = 8.0;
pub const CORNER_CONTROL: u8 = 7;
pub const CORNER_PANEL: u8 = 9;
pub const CORNER_WINDOW_SMALL: u8 = 4;
pub const CORNER_WINDOW: u8 = 8;
pub const LINE_THIN: f32 = 1.0;
pub const LINE_THICK: f32 = 2.0;
/// Space around a window for the shadow we draw.
pub const FRAME_ROOM: f32 = 20.0;
pub const TEXT_COLOR: u32 = 0xf1f5f7;
pub const INK_COLOR: u32 = 0x101818;
pub const DANGER_COLOR: u32 = 0xf79a9a;
pub const WARNING_COLOR: u32 = 0xf2c67c;
pub const SUCCESS_COLOR: u32 = 0x92dca4;
pub const INFO_COLOR: u32 = 0x8ec7ff;
pub const SURFACE_PART: u32 = 35;
pub const HOVER_PART: u32 = 12;
pub const ACTIVE_PART: u32 = 22;
/// To the right, down, and how soft.
pub const POPUP_SHADOW: ([i8; 2], u8) = ([6, 10], 8);
/// To the right, down, and how soft.
pub const WINDOW_SHADOW: ([i8; 2], u8) = ([10, 20], 15);
/// To the right, down, and how soft.
pub const FRAME_SHADOW: ([i8; 2], u8) = ([0, 4], 28);

/// Background, raised, line, muted and accent of each product.
#[rustfmt::skip]
pub const PALETTES: [(&str, [u32; 5]); 26] = [
    ("corewiz", [0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff]),
    ("shellwiz", [0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff]),
    ("startwiz", [0x171916, 0x242720, 0x494637, 0xcecbb8, 0xf7d56f]),
    ("keywiz", [0x171916, 0x242720, 0x494637, 0xcecbb8, 0xf7d56f]),
    ("spacewiz", [0x101818, 0x172121, 0x2a3b35, 0xa4b8af, 0x78e7bb]),
    ("filewiz", [0x101818, 0x172121, 0x2a3b35, 0xa4b8af, 0x78e7bb]),
    ("searchwiz", [0x11151c, 0x171c25, 0x2d3643, 0xacbbca, 0x6fe2bd]),
    ("copywiz", [0x17130e, 0x201a12, 0x3d3224, 0xd2c3ad, 0xffc46b]),
    ("zipwiz", [0x0e1a20, 0x13252a, 0x2e5056, 0xb3cfd0, 0x57dcca]),
    ("mcpwiz", [0x0c1421, 0x111c2c, 0x334968, 0xadbed7, 0x8ab8ff]),
    ("diskwiz", [0x101b23, 0x182833, 0x315062, 0xb0cad4, 0x6ed3f0]),
    ("apiwiz", [0x101c20, 0x17292c, 0x335256, 0xb2cbcb, 0x73e3ec]),
    ("grepwiz", [0x1d1613, 0x2a211c, 0x553b2f, 0xd4bab0, 0xffa97e]),
    ("hashwiz", [0x1d1a11, 0x2a2517, 0x544730, 0xd4c9a9, 0xf7d56f]),
    ("watchwiz", [0x1e1518, 0x2b1d23, 0x52363d, 0xd4b9bd, 0xf79a9a]),
    ("benchwiz", [0x131b14, 0x1e2a20, 0x39543d, 0xb9cbb4, 0x9bdc91]),
    ("docwiz", [0x101820, 0x192630, 0x30404e, 0xafc2cf, 0x82c9ff]),
    ("exewiz", [0x0e1a20, 0x13252a, 0x2e5056, 0xb3cfd0, 0x57dcca]),
    ("storewiz", [0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff]),
    ("taskwiz", [0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff]),
    ("bootwiz", [0x1d1613, 0x2a211c, 0x553b2f, 0xd4bab0, 0xffa97e]),
    ("sortwiz", [0x0e1a20, 0x13252a, 0x2e5056, 0xb3cfd0, 0x57dcca]),
    ("loginwiz", [0x111821, 0x192532, 0x344658, 0xb6c8d9, 0x82c9ff]),
    ("termwiz", [0x0e181d, 0x152429, 0x30494e, 0xb2cbcb, 0x6be4bd]),
    ("notewiz", [0x161620, 0x20202e, 0x403c56, 0xc3bdd7, 0xbba7ff]),
    ("contextwiz", [0x111a26, 0x192839, 0x334c64, 0xb6cbdf, 0x85d8ff]),
];

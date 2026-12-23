//! Mapa tecla->LED (ABNT2) e geometria fisica do Husky HTG200 (full-size).

#[derive(Clone, Copy, PartialEq)]
pub struct KeyDef {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub led: i32, // negativo = sem LED dedicado (id virtual)
}

pub const MAIN: &[KeyDef] = &[
    // linha 0: funcao (grupos com espaco, como no HTG200 fisico)
    KeyDef { name: "Esc", x: 0.0, y: 0.0, w: 1.0, h: 1.0, led: 0 },
    KeyDef { name: "F1", x: 2.0, y: 0.0, w: 1.0, h: 1.0, led: 1 },
    KeyDef { name: "F2", x: 3.0, y: 0.0, w: 1.0, h: 1.0, led: 2 },
    KeyDef { name: "F3", x: 4.0, y: 0.0, w: 1.0, h: 1.0, led: 3 },
    KeyDef { name: "F4", x: 5.0, y: 0.0, w: 1.0, h: 1.0, led: 4 },
    KeyDef { name: "F5", x: 7.0, y: 0.0, w: 1.0, h: 1.0, led: 5 },
    KeyDef { name: "F6", x: 8.0, y: 0.0, w: 1.0, h: 1.0, led: 6 },
    KeyDef { name: "F7", x: 9.0, y: 0.0, w: 1.0, h: 1.0, led: 7 },
    KeyDef { name: "F8", x: 10.0, y: 0.0, w: 1.0, h: 1.0, led: 8 },
    KeyDef { name: "F9", x: 12.0, y: 0.0, w: 1.0, h: 1.0, led: 9 },
    KeyDef { name: "F10", x: 13.0, y: 0.0, w: 1.0, h: 1.0, led: 10 },
    KeyDef { name: "F11", x: 14.0, y: 0.0, w: 1.0, h: 1.0, led: 11 },
    KeyDef { name: "F12", x: 15.0, y: 0.0, w: 1.0, h: 1.0, led: 12 },
    KeyDef { name: "PrtSc", x: 16.5, y: 0.0, w: 1.0, h: 1.0, led: 14 },
    KeyDef { name: "ScrLk", x: 17.5, y: 0.0, w: 1.0, h: 1.0, led: 15 },
    KeyDef { name: "Pause", x: 18.5, y: 0.0, w: 1.0, h: 1.0, led: 16 },
    KeyDef { name: "M1", x: 19.5, y: 0.0, w: 1.0, h: 1.0, led: -13 },
    KeyDef { name: "M2", x: 20.5, y: 0.0, w: 1.0, h: 1.0, led: -14 },
    KeyDef { name: "M3", x: 21.5, y: 0.0, w: 1.0, h: 1.0, led: -15 },
    // linha 1
    KeyDef { name: "'", x: 0.0, y: 1.0, w: 1.0, h: 1.0, led: 21 },
    KeyDef { name: "1", x: 1.0, y: 1.0, w: 1.0, h: 1.0, led: 22 },
    KeyDef { name: "2", x: 2.0, y: 1.0, w: 1.0, h: 1.0, led: 23 },
    KeyDef { name: "3", x: 3.0, y: 1.0, w: 1.0, h: 1.0, led: 24 },
    KeyDef { name: "4", x: 4.0, y: 1.0, w: 1.0, h: 1.0, led: 25 },
    KeyDef { name: "5", x: 5.0, y: 1.0, w: 1.0, h: 1.0, led: 26 },
    KeyDef { name: "6", x: 6.0, y: 1.0, w: 1.0, h: 1.0, led: 27 },
    KeyDef { name: "7", x: 7.0, y: 1.0, w: 1.0, h: 1.0, led: 28 },
    KeyDef { name: "8", x: 8.0, y: 1.0, w: 1.0, h: 1.0, led: 29 },
    KeyDef { name: "9", x: 9.0, y: 1.0, w: 1.0, h: 1.0, led: 30 },
    KeyDef { name: "0", x: 10.0, y: 1.0, w: 1.0, h: 1.0, led: 31 },
    KeyDef { name: "-", x: 11.0, y: 1.0, w: 1.0, h: 1.0, led: 32 },
    KeyDef { name: "=", x: 12.0, y: 1.0, w: 1.0, h: 1.0, led: 33 },
    KeyDef { name: "Bksp", x: 13.0, y: 1.0, w: 2.0, h: 1.0, led: 34 },
    // linha 2
    KeyDef { name: "Tab", x: 0.0, y: 2.0, w: 1.5, h: 1.0, led: 42 },
    KeyDef { name: "Q", x: 1.5, y: 2.0, w: 1.0, h: 1.0, led: 43 },
    KeyDef { name: "W", x: 2.5, y: 2.0, w: 1.0, h: 1.0, led: 44 },
    KeyDef { name: "E", x: 3.5, y: 2.0, w: 1.0, h: 1.0, led: 45 },
    KeyDef { name: "R", x: 4.5, y: 2.0, w: 1.0, h: 1.0, led: 46 },
    KeyDef { name: "T", x: 5.5, y: 2.0, w: 1.0, h: 1.0, led: 47 },
    KeyDef { name: "Y", x: 6.5, y: 2.0, w: 1.0, h: 1.0, led: 48 },
    KeyDef { name: "U", x: 7.5, y: 2.0, w: 1.0, h: 1.0, led: 49 },
    KeyDef { name: "I", x: 8.5, y: 2.0, w: 1.0, h: 1.0, led: 50 },
    KeyDef { name: "O", x: 9.5, y: 2.0, w: 1.0, h: 1.0, led: 51 },
    KeyDef { name: "P", x: 10.5, y: 2.0, w: 1.0, h: 1.0, led: 52 },
    KeyDef { name: "\u{b4}", x: 11.5, y: 2.0, w: 1.0, h: 1.0, led: 53 },
    KeyDef { name: "[", x: 12.5, y: 2.0, w: 1.0, h: 1.0, led: 54 },
    KeyDef { name: "]", x: 13.5, y: 2.0, w: 1.0, h: 1.0, led: 75 },
    // linha 3
    KeyDef { name: "Caps", x: 0.0, y: 3.0, w: 1.75, h: 1.0, led: 63 },
    KeyDef { name: "A", x: 1.75, y: 3.0, w: 1.0, h: 1.0, led: 64 },
    KeyDef { name: "S", x: 2.75, y: 3.0, w: 1.0, h: 1.0, led: 65 },
    KeyDef { name: "D", x: 3.75, y: 3.0, w: 1.0, h: 1.0, led: 66 },
    KeyDef { name: "F", x: 4.75, y: 3.0, w: 1.0, h: 1.0, led: 67 },
    KeyDef { name: "G", x: 5.75, y: 3.0, w: 1.0, h: 1.0, led: 68 },
    KeyDef { name: "H", x: 6.75, y: 3.0, w: 1.0, h: 1.0, led: 69 },
    KeyDef { name: "J", x: 7.75, y: 3.0, w: 1.0, h: 1.0, led: 70 },
    KeyDef { name: "K", x: 8.75, y: 3.0, w: 1.0, h: 1.0, led: 71 },
    KeyDef { name: "L", x: 9.75, y: 3.0, w: 1.0, h: 1.0, led: 72 },
    KeyDef { name: "\u{c7}", x: 10.75, y: 3.0, w: 1.0, h: 1.0, led: 73 },
    KeyDef { name: ";", x: 11.75, y: 3.0, w: 1.0, h: 1.0, led: 74 },
    KeyDef { name: "'", x: 12.75, y: 3.0, w: 1.0, h: 1.0, led: 75 },
    KeyDef { name: "Ent", x: 13.75, y: 3.0, w: 1.0, h: 1.0, led: 76 },
    // linha 4
    KeyDef { name: "LSft", x: 0.0, y: 4.0, w: 1.25, h: 1.0, led: 84 },
    KeyDef { name: "\\", x: 1.25, y: 4.0, w: 1.0, h: 1.0, led: 85 },
    KeyDef { name: "Z", x: 2.25, y: 4.0, w: 1.0, h: 1.0, led: 86 },
    KeyDef { name: "X", x: 3.25, y: 4.0, w: 1.0, h: 1.0, led: 87 },
    KeyDef { name: "C", x: 4.25, y: 4.0, w: 1.0, h: 1.0, led: 88 },
    KeyDef { name: "V", x: 5.25, y: 4.0, w: 1.0, h: 1.0, led: 89 },
    KeyDef { name: "B", x: 6.25, y: 4.0, w: 1.0, h: 1.0, led: 90 },
    KeyDef { name: "N", x: 7.25, y: 4.0, w: 1.0, h: 1.0, led: 91 },
    KeyDef { name: "M", x: 8.25, y: 4.0, w: 1.0, h: 1.0, led: 92 },
    KeyDef { name: ",", x: 9.25, y: 4.0, w: 1.0, h: 1.0, led: 93 },
    KeyDef { name: ".", x: 10.25, y: 4.0, w: 1.0, h: 1.0, led: 94 },
    KeyDef { name: ";", x: 11.25, y: 4.0, w: 1.0, h: 1.0, led: 95 },
    KeyDef { name: "/?", x: 12.25, y: 4.0, w: 1.0, h: 1.0, led: 96 },
    KeyDef { name: "RSft", x: 13.25, y: 4.0, w: 1.5, h: 1.0, led: 97 },
    // linha 5
    KeyDef { name: "Ctrl", x: 0.0, y: 5.0, w: 1.0, h: 1.0, led: 105 },
    KeyDef { name: "Win", x: 1.0, y: 5.0, w: 1.0, h: 1.0, led: 106 },
    KeyDef { name: "Alt", x: 2.0, y: 5.0, w: 1.0, h: 1.0, led: 107 },
    KeyDef { name: "Spc", x: 3.0, y: 5.0, w: 6.5, h: 1.0, led: 108 },
    KeyDef { name: "AltGr", x: 9.5, y: 5.0, w: 1.0, h: 1.0, led: 116 },
    KeyDef { name: "Menu", x: 10.75, y: 5.0, w: 1.0, h: 1.0, led: 111 },
    KeyDef { name: "Ctrl", x: 11.75, y: 5.0, w: 1.0, h: 1.0, led: 113 },
    KeyDef { name: "FN", x: 12.75, y: 5.0, w: 1.0, h: 1.0, led: 110 },
];

pub const NAV: &[KeyDef] = &[
    KeyDef { name: "Ins", x: 16.5, y: 1.0, w: 1.0, h: 1.0, led: 35 },
    KeyDef { name: "Home", x: 17.5, y: 1.0, w: 1.0, h: 1.0, led: 36 },
    KeyDef { name: "PgUp", x: 18.5, y: 1.0, w: 1.0, h: 1.0, led: 37 },
    KeyDef { name: "Del", x: 16.5, y: 2.0, w: 1.0, h: 1.0, led: 56 },
    KeyDef { name: "End", x: 17.5, y: 2.0, w: 1.0, h: 1.0, led: 57 },
    KeyDef { name: "PgDn", x: 18.5, y: 2.0, w: 1.0, h: 1.0, led: 58 },
];

pub const ARROWS: &[KeyDef] = &[
    KeyDef { name: "Up", x: 17.5, y: 4.0, w: 1.0, h: 1.0, led: 99 },
    KeyDef { name: "Left", x: 16.5, y: 5.0, w: 1.0, h: 1.0, led: 119 },
    KeyDef { name: "Down", x: 17.5, y: 5.0, w: 1.0, h: 1.0, led: 120 },
    KeyDef { name: "Right", x: 18.5, y: 5.0, w: 1.0, h: 1.0, led: 121 },
];

pub const NUMPAD: &[KeyDef] = &[
    KeyDef { name: "Num", x: 19.5, y: 1.0, w: 1.0, h: 1.0, led: 38 },
    KeyDef { name: "/", x: 20.5, y: 1.0, w: 1.0, h: 1.0, led: 39 },
    KeyDef { name: "*", x: 21.5, y: 1.0, w: 1.0, h: 1.0, led: 40 },
    KeyDef { name: "-", x: 22.5, y: 1.0, w: 1.0, h: 1.0, led: 41 },
    KeyDef { name: "7", x: 19.5, y: 2.0, w: 1.0, h: 1.0, led: 59 },
    KeyDef { name: "8", x: 20.5, y: 2.0, w: 1.0, h: 1.0, led: 60 },
    KeyDef { name: "9", x: 21.5, y: 2.0, w: 1.0, h: 1.0, led: 61 },
    KeyDef { name: "+", x: 22.5, y: 2.0, w: 1.0, h: 1.0, led: 62 },
    KeyDef { name: "4", x: 19.5, y: 3.0, w: 1.0, h: 1.0, led: 80 },
    KeyDef { name: "5", x: 20.5, y: 3.0, w: 1.0, h: 1.0, led: 81 },
    KeyDef { name: "6", x: 21.5, y: 3.0, w: 1.0, h: 1.0, led: 82 },
    KeyDef { name: ".", x: 22.5, y: 3.0, w: 1.0, h: 1.0, led: 83 },
    KeyDef { name: "1", x: 19.5, y: 4.0, w: 1.0, h: 1.0, led: 101 },
    KeyDef { name: "2", x: 20.5, y: 4.0, w: 1.0, h: 1.0, led: 102 },
    KeyDef { name: "3", x: 21.5, y: 4.0, w: 1.0, h: 1.0, led: 103 },
    KeyDef { name: "NE", x: 22.5, y: 4.0, w: 1.0, h: 2.0, led: 104 },
    KeyDef { name: "0", x: 19.5, y: 5.0, w: 2.0, h: 1.0, led: 123 },
    KeyDef { name: "Del.", x: 21.5, y: 5.0, w: 1.0, h: 1.0, led: 124 },
];

pub fn all_keys() -> Vec<KeyDef> {
    [MAIN, NAV, ARROWS, NUMPAD].concat()
}

pub const N_LED: usize = 126;
pub const ROWS: f32 = 6.0;
pub const COLS: f32 = 21.0;

/// Mapa HID (usage code) -> indice do LED, para os efeitos reativos.
pub fn led_from_hid(code: u8) -> Option<i32> {
    const MAP: &[(u8, i32)] = &[
        (0x04, 64), (0x05, 90), (0x06, 88), (0x07, 66), (0x08, 45), (0x09, 67),
        (0x0A, 68), (0x0B, 69), (0x0C, 50), (0x0D, 70), (0x0E, 71), (0x0F, 72),
        (0x10, 92), (0x11, 91), (0x12, 51), (0x13, 52), (0x14, 43), (0x15, 46),
        (0x16, 65), (0x17, 47), (0x18, 49), (0x19, 89), (0x1A, 44), (0x1B, 87),
        (0x1C, 48), (0x1D, 86),
        (0x1E, 22), (0x1F, 23), (0x20, 24), (0x21, 25), (0x22, 26), (0x23, 27),
        (0x24, 28), (0x25, 29), (0x26, 30), (0x27, 31),
        (0x28, 76), (0x29, 0), (0x2A, 34), (0x2B, 42), (0x2C, 108), (0x2D, 32),
        (0x2E, 33), (0x2F, 54), (0x30, 75), (0x31, 85), (0x33, 74), (0x34, 75),
        (0x36, 93), (0x37, 94), (0x38, 96), (0x39, 63),
        (0x3A, 1), (0x3B, 2), (0x3C, 3), (0x3D, 4), (0x3E, 5), (0x3F, 6),
        (0x40, 7), (0x41, 8), (0x42, 9), (0x43, 10), (0x44, 11), (0x45, 12),
        (0x46, 14), (0x47, 15), (0x48, 16),
        (0x49, 35), (0x4A, 36), (0x4B, 37), (0x4C, 56), (0x4D, 57), (0x4E, 58),
        (0x4F, 121), (0x50, 119), (0x51, 120), (0x52, 99),
        (0x53, 38), (0x54, 39), (0x55, 40), (0x56, 41), (0x57, 62), (0x58, 104),
        (0x59, 101), (0x5A, 102), (0x5B, 103), (0x5C, 80), (0x5D, 81), (0x5E, 82),
        (0x5F, 59), (0x60, 60), (0x61, 61), (0x62, 123), (0x63, 124),
    ];
    MAP.iter().find(|(c, _)| *c == code).map(|(_, l)| *l)
}

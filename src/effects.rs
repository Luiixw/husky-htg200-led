//! Motor de efeitos: estado por tecla e renderizacao do frame RGB.
use crate::layout::{COLS, N_LED, ROWS};
use std::collections::HashMap;

pub const EFFECTS: &[(u8, &str)] = &[
    (0, "Desligado"),
    (1, "Cor estatica"),
    (2, "Respiracao"),
    (4, "Onda"),
    (5, "Ondulacao"),
    (7, "Difusao"),
    (8, "Neon"),
    (9, "Persiana"),
    (11, "Flor"),
];

#[derive(Clone, Copy, PartialEq)]
pub struct KeyState {
    pub color: (u8, u8, u8),
    pub color2: (u8, u8, u8),
    pub effect: u8,
    pub bright: u8,
    pub on: bool,
    pub speed: u8,
    pub dir: i32,
    pub intensity: u8,
    pub bg: (u8, u8, u8),
}

impl Default for KeyState {
    fn default() -> Self {
        KeyState {
            color: (70, 70, 78),
            color2: (0, 0, 0),
            effect: 1,
            bright: 255,
            on: true,
            speed: 3,
            dir: 1,
            intensity: 100,
            bg: (0, 0, 0),
        }
    }
}

pub fn hsv_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

pub struct Engine {
    pub keys: HashMap<i32, KeyState>,
    pub sel: std::collections::HashSet<i32>,
    pub flash: HashMap<i32, f64>,
    drops: Vec<(f32, f32)>, // y, sp por coluna
    stars: Vec<(f32, f32, f32)>,
}

impl Engine {
    pub fn new() -> Engine {
        let mut keys = HashMap::new();
        for i in 0..N_LED as i32 {
            keys.insert(i, KeyState::default());
        }
        for i in -1..=-16 {
            keys.insert(i, KeyState::default());
        }
        let drops = (0..COLS as usize)
            .map(|c| {
                (
                    (c as f32 * 0.37).rem_euclid(1.0) * ROWS,
                    0.5 + 0.3 * (c as f32 % 4.0),
                )
            })
            .collect();
        let stars = (0..40)
            .map(|i| {
                (
                    (i as f32 * 0.618).rem_euclid(1.0),
                    (i as f32 * 0.381).rem_euclid(1.0),
                    (i as f32 * 0.123).rem_euclid(1.0) * 6.0,
                )
            })
            .collect();
        Engine { keys, sel: Default::default(), flash: Default::default(), drops, stars }
    }

    pub fn apply(&mut self, idxs: &[i32], f: impl Fn(&mut KeyState)) {
        for i in idxs {
            if let Some(st) = self.keys.get_mut(i) {
                f(st);
            }
        }
    }

    pub fn render(&mut self, t: f64, bright: u8, frame: &mut Vec<u8>) {
        frame.clear();
        frame.resize(N_LED * 3, 0);
        let sp = self.keys.get(&0).map(|k| k.speed as f32 / 3.0).unwrap_or(1.0);
        let br_base = bright as f32 / 4.0;
        // poda o flash antigo (evita crescimento sem limite)
        self.flash.retain(|_, ft| t - *ft < 1.0);
        // atualiza os drops uma vez por frame (antes era 6x por frame, dentro do loop de LEDs)
        for d in &mut self.drops {
            d.0 = (d.0 + d.1 * sp * 0.15).rem_euclid(ROWS + 2.0);
        }
        for i in 0..N_LED as i32 {
            let st = match self.keys.get(&i) {
                Some(s) => *s,
                None => continue,
            };

            if !st.on || st.effect == 0 {
                frame[i as usize * 3] = st.bg.0;
                frame[i as usize * 3 + 1] = st.bg.1;
                frame[i as usize * 3 + 2] = st.bg.2;
                continue;
            }
            let (mut r, mut g, mut b) = st.color;
            let br = st.bright as f32 / 255.0 * br_base * (st.intensity as f32 / 100.0);
            let e = st.effect;
            let mut f = 1.0f32;
            let ii = i as f32;
            match e {
                2 => f = 0.5 + 0.5 * ((t * 0.5 * sp as f64 * std::f64::consts::PI * 2.0).sin() as f32),
                3 | 13 => {
                    if let Some(&ft) = self.flash.get(&i) {
                        let dt = t - ft as f64;
                        if dt < 0.4 {
                            f = 1.0 - (dt as f32) / 0.4;
                            r = 255; g = 255; b = 255;
                        } else {
                            f = 0.12;
                        }
                    } else {
                        f = 0.12;
                    }
                }
                4 => f = 0.5 + 0.5 * ((t * 0.5 * sp as f64 * std::f64::consts::PI * 2.0 + (ii as f64) * 0.3 * (st.dir as f64)).sin() as f32),
                5 => {
                    let cx = COLS / 2.0;
                    let cy = ROWS / 2.0;
                    let d = ((ii % COLS - cx).powi(2) + (ii / COLS - cy).powi(2)).sqrt();
                    f = 0.5 + 0.5 * ((t * sp as f64 * std::f64::consts::PI * 2.0 - d as f64 * 0.6).sin() as f32);
                }
                6 => {
                    let col = (ii % COLS as f32) as usize;
                    let d = &self.drops[col];
                    let dy = (ii / COLS - d.0).abs();
                    f = (1.0 - dy * 0.45).max(0.0);
                }
                7 => {
                    f = (0.5 + 0.5 * ((t * 2.0 * sp as f64 + ii as f64 * 1.7).sin() * (t * 1.3 * sp as f64 + ii as f64 * 0.9).sin()) as f32).max(0.0);
                }
                8 => {
                    let (nr, ng, nb) = hsv_rgb(t as f32 * 90.0 * sp + ii * 14.0, 1.0, 1.0);
                    r = nr; g = ng; b = nb;
                    f = 0.6 + 0.4 * ((t * 4.0 * sp as f64 + ii as f64).sin() as f32);
                }
                9 => {
                    let ph = (t * sp as f64 * 2.0) as f32 % 2.0;
                    let row = ii / COLS;
                    f = if (row - ph).abs() < 0.6 { 1.0 } else { 0.05 };
                }
                10 => {
                    let (sx, sy, ph) = self.stars[(ii as usize) % self.stars.len()];
                    let tw = 0.5 + 0.5 * ((t * 3.0 * sp as f64 + ph as f64 * 6.0).sin() as f32);
                    f = if (ii % COLS - sx * COLS).abs() < 0.5 && (ii / COLS - sy * ROWS).abs() < 0.5 { tw } else { 0.05 };
                    r = 200; g = 220; b = 255;
                }
                11 => {
                    let cx = COLS / 2.0;
                    let cy = ROWS / 2.0;
                    let d = ((ii % COLS - cx).powi(2) + (ii / COLS - cy).powi(2)).sqrt();
                    let w = (t * sp as f64 * 2.0) as f32 % 6.0;
                    f = (1.0 - (d - w).abs() * 0.5).max(0.0);
                }
                12 => {
                    let pressed = self
                        .flash
                        .iter()
                        .any(|(&j, &ft)| {
                            (t - ft as f64) < 0.4
                                && j / (COLS as i32) == i as i32 / (COLS as i32)
                        });
                    f = if pressed { 1.0 } else { 0.12 };
                    if pressed { r = 255; g = 255; b = 255; }
                }
                _ => {}
            }
            frame[i as usize * 3] = (r as f32 * br * f) as u8;
            frame[i as usize * 3 + 1] = (g as f32 * br * f) as u8;
            frame[i as usize * 3 + 2] = (b as f32 * br * f) as u8;
        }
    }
}

//! Perfis: salvar/carregar estado das teclas em JSON.
use crate::effects::KeyState;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct ProfileKey {
    pub color: [u8; 3],
    pub color2: [u8; 3],
    pub effect: u8,
    pub bright: u8,
    pub on: bool,
    pub speed: u8,
    pub dir: i32,
    pub intensity: u8,
    pub bg: [u8; 3],
}

#[derive(Serialize, Deserialize)]
pub struct Profile {
    pub keys: std::collections::HashMap<String, ProfileKey>,
}

fn dir() -> PathBuf {
    let p = PathBuf::from("profiles");
    std::fs::create_dir_all(&p).ok();
    p
}

pub fn list() -> Vec<String> {
    let mut v = vec![];
    if let Ok(rd) = std::fs::read_dir(dir()) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "json") {
                if let Some(s) = p.file_stem().and_then(|x| x.to_str()) {
                    v.push(s.to_string());
                }
            }
        }
    }
    v.sort();
    v
}

pub fn save(name: &str, p: &Profile) -> std::io::Result<()> {
    let s = serde_json::to_string(p)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(dir().join(format!("{name}.json")), s)
}

pub fn load(name: &str) -> Option<Profile> {
    let s = std::fs::read_to_string(dir().join(format!("{name}.json"))).ok()?;
    serde_json::from_str(&s).ok()
}

/// Estado por-tecla do app (cores, efeitos, ligado/desligado, brilho,
/// velocidade, direção, intensidade, fundo e seleção). O firmware nao tem
/// efeito por-tecla, entao a persistencia e do proprio app: salvo em
/// `estado.json` ao fechar e restaurado ao abrir.
#[derive(Serialize, Deserialize)]
pub struct StateFile {
    pub keys: std::collections::HashMap<String, ProfileKey>,
    pub sel: Vec<i32>,
}

pub fn save_state(
    keys: &std::collections::HashMap<i32, KeyState>,
    sel: &std::collections::HashSet<i32>,
) -> std::io::Result<()> {
    let m: std::collections::HashMap<String, ProfileKey> = keys
        .iter()
        .filter_map(|(k, v)| {
            Some((
                k.to_string(),
                ProfileKey {
                    color: [v.color.0, v.color.1, v.color.2],
                    color2: [v.color2.0, v.color2.1, v.color2.2],
                    effect: v.effect,
                    bright: v.bright,
                    on: v.on,
                    speed: v.speed,
                    dir: v.dir,
                    intensity: v.intensity,
                    bg: [v.bg.0, v.bg.1, v.bg.2],
                },
            ))
        })
        .collect();
    let mut sv = sel.iter().cloned().collect::<Vec<_>>();
    sv.sort();
    let s = serde_json::to_string(&StateFile { keys: m, sel: sv })
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write("estado.json", s)
}

pub fn load_state() -> Option<(
    std::collections::HashMap<i32, KeyState>,
    std::collections::HashSet<i32>,
)> {
    let s = std::fs::read_to_string("estado.json").ok()?;
    let f: StateFile = serde_json::from_str(&s).ok()?;
    let mut keys = std::collections::HashMap::new();
    for (k, v) in f.keys {
        if let Ok(idx) = k.parse::<i32>() {
            keys.insert(
                idx,
                KeyState {
                    color: (v.color[0], v.color[1], v.color[2]),
                    color2: (v.color2[0], v.color2[1], v.color2[2]),
                    effect: v.effect,
                    bright: v.bright,
                    on: v.on,
                    speed: v.speed,
                    dir: v.dir,
                    intensity: v.intensity,
                    bg: (v.bg[0], v.bg[1], v.bg[2]),
                },
            );
        }
    }
    let sel = f.sel.into_iter().collect();
    Some((keys, sel))
}

//! Perfis: salvar/carregar estado das teclas em JSON.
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

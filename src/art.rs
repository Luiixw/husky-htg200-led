//! Carga das imagens HUSKY (assets/). As PNGs ja tem fundo transparente
//! (alpha 0 nos cantos); usamos o canal alpha diretamente, sem flood-fill.
use eframe::egui::ColorImage;

pub fn load_rgba(path: &str) -> Option<ColorImage> {
    let img = image::open(path).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba.into_raw()))
}
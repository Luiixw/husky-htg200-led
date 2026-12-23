//! Interface egui: tema escuro, sidebar, paginas, teclado renderizado.
use eframe::egui;
use egui::{Color32, Pos2, Rect, Stroke, StrokeKind};

use crate::effects::{Engine, EFFECTS};
use crate::layout::{all_keys, N_LED};
use crate::profiles;
use crate::transport::Keyboard;

pub const BG: Color32 = Color32::from_rgb(10, 11, 15);
pub const PANEL: Color32 = Color32::from_rgb(17, 19, 25);
pub const CARD: Color32 = Color32::from_rgb(25, 28, 36);
pub const ACCENT: Color32 = Color32::from_rgb(122, 189, 182);
pub const TXT: Color32 = Color32::from_rgb(226, 229, 234);
pub const DIM: Color32 = Color32::from_rgb(128, 133, 141);

#[derive(PartialEq, Clone, Copy)]
pub enum Page { Home, Keys, Prof }

/// Familia da fonte futurista (Orbitron) para titulos e destaques.
fn orb(size: f32) -> egui::FontId {
    egui::FontId {
        family: egui::FontFamily::Name("orbitron".into()),
        size,
    }
}

/// Slider moderno: trilha arredondada, preenchimento laranja e alça circular.
/// Retorna true se o valor mudou nesta frame.
fn slider_modern(ui: &mut egui::Ui, label: &str, val: &mut i32, range: std::ops::RangeInclusive<i32>) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).color(TXT));
        let (rect, resp) = ui
            .allocate_exact_size(egui::vec2(ui.available_width().min(220.0), 18.0), egui::Sense::click_and_drag());
        let p = ui.painter();
        let rad = 9.0;
        // trilha
        p.rect(rect, rad, CARD, Stroke::NONE, StrokeKind::Middle);
        let (lo, hi) = (*range.start() as f32, *range.end() as f32);
        let frac = ((*val as f32 - lo) / (hi - lo)).clamp(0.0, 1.0);
        // preenchimento
        let fill_w = rect.width() * frac;
        if fill_w > rad {
            p.rect_filled(
                egui::Rect::from_min_size(rect.left_top(), egui::vec2(fill_w, rect.height())),
                rad,
                ACCENT,
            );
        }
        // alca
        let hx = rect.left() + fill_w;
        p.circle_filled(egui::Pos2::new(hx, rect.center().y), 7.0, ACCENT);
        p.circle_filled(egui::Pos2::new(hx, rect.center().y), 4.0, BG);
        // drag
        if resp.dragged() || resp.clicked() {
            let x = resp.interact_pointer_pos().map_or(rect.center().x, |p| p.x);
            let f = ((x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            let nv = (lo + f * (hi - lo)).round() as i32;
            if nv != *val {
                *val = nv;
                changed = true;
            }
        }
    });
    changed
}

/// Seletor de cor por gradiente: quadrado matiz/saturacao + slider de valor.
/// Clique ou arraste em qualquer ponto escolhe a cor exata.
fn gradient_picker(ui: &mut egui::Ui, col: &mut (i32, i32, i32), val: &mut i32) {
    let size = egui::vec2(170.0, 120.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let p = ui.painter();
    let cols = 17usize;
    let rows = 12usize;
    let cw = rect.width() / cols as f32;
    let ch = rect.height() / rows as f32;
    for ry in 0..rows {
        for rx in 0..cols {
            let h = (rx as f32 + 0.5) / cols as f32 * 360.0;
            let s = (ry as f32 + 0.5) / rows as f32;
            let (r, g, b) = crate::effects::hsv_rgb(h, s, 1.0);
            let cr = egui::Rect::from_min_size(
                egui::Pos2::new(rect.min.x + rx as f32 * cw, rect.min.y + ry as f32 * ch),
                egui::vec2(cw + 0.5, ch + 0.5),
            );
            p.rect_filled(cr, 1.0, Color32::from_rgb(r, g, b));
        }
    }
    p.rect_stroke(rect, 4.0, Stroke::new(1.0, CARD), StrokeKind::Middle);
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let fx = ((pos.x - rect.min.x) / rect.width()).clamp(0.0, 1.0);
            let fy = ((pos.y - rect.min.y) / rect.height()).clamp(0.0, 1.0);
            let (r, g, b) =
                crate::effects::hsv_rgb(fx * 360.0, fy, (*val as f32 / 255.0).max(0.05));
            *col = (r as i32, g as i32, b as i32);
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct ImgRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    uv: [f32; 4],
}

#[derive(serde::Serialize, serde::Deserialize)]
struct ImgLayout {
    dog: ImgRect,
    stand: ImgRect,
}

fn save_img_layout(app: &App) {
    let l = ImgLayout {
        dog: ImgRect {
            x: app.dog_rect.min.x,
            y: app.dog_rect.min.y,
            w: app.dog_rect.width(),
            h: app.dog_rect.height(),
            uv: [app.dog_uv.min.x, app.dog_uv.min.y, app.dog_uv.max.x, app.dog_uv.max.y],
        },
        stand: ImgRect {
            x: app.stand_rect.min.x,
            y: app.stand_rect.min.y,
            w: app.stand_rect.width(),
            h: app.stand_rect.height(),
            uv: [app.stand_uv.min.x, app.stand_uv.min.y, app.stand_uv.max.x, app.stand_uv.max.y],
        },
    };
    let _ = std::fs::write(
        "imagens_layout.json",
        serde_json::to_string_pretty(&l)
            .map_err(|e| e.to_string())
            .unwrap_or_default(),
    );
}

pub struct App {
    pub kb: Option<Keyboard>,
    pub shared: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    pub lit: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub bg: Option<std::thread::JoinHandle<()>>,
    pub eng: Engine,
    pub page: Page,
    pub status: String,
    pub bright: u8,
    pub t0: std::time::Instant,
    pub keys_rect: Vec<(Rect, i32)>,
    pub keys_cache: Vec<crate::layout::KeyDef>,
    pub drag: Option<(Pos2, Pos2)>,
    pub drag_start: Option<Pos2>,
    pub col1: (i32, i32, i32),
    pub col2: (i32, i32, i32),
    pub colv: i32,
    pub eff_bright: i32,
    pub eff_speed: i32,
    pub eff_dir: i32,
    pub eff_int: i32,
    pub eff_sel: u8,
    pub prof_name: String,
    pub profs: Vec<String>,
    pub anim: f32,
    pub last_t: f64,
    pub prev_page: Page,
    pub kb_lit: bool,
    pub cfg_sent: bool,
    pub last_send: std::time::Instant,
    pub head_tex: egui::TextureHandle,
    pub stand_tex: egui::TextureHandle,
    pub oem_tex: egui::TextureHandle,
    pub edit: bool,
    pub dog_rect: egui::Rect,
    pub dog_uv: egui::Rect,
    pub stand_rect: egui::Rect,
    pub stand_uv: egui::Rect,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        // fontes cyberpunk: Orbitron (titulos/destaques) + Rajdhani (corpo)
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "orbitron".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/orbitron.ttf"
            ))),
        );
        fonts.font_data.insert(
            "rajdhani".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../assets/rajdhani.ttf"
            ))),
        );
        fonts
            .families
            .insert(egui::FontFamily::Name("orbitron".into()), vec!["orbitron".to_owned()]);
        fonts.families.insert(
            egui::FontFamily::Proportional,
            vec!["rajdhani".to_owned(), "egui-icons".to_owned()],
        );
        cc.egui_ctx.set_fonts(fonts);

        let load = |name: &str, path: &str| -> egui::TextureHandle {
            let im = crate::art::load_rgba(path)
                .unwrap_or_else(|| egui::ColorImage::filled([4, 4], Color32::TRANSPARENT));
            cc.egui_ctx.load_texture(name, im, egui::TextureOptions::LINEAR)
        };
        let head_tex = load("head", "assets/head.png");
        // silhueta preta: recolore para o acento ciano para ficar visivel no fundo escuro
        let mut stand_im = crate::art::load_rgba("assets/standing.png")
            .unwrap_or_else(|| egui::ColorImage::filled([4, 4], Color32::TRANSPARENT));
        for p in stand_im.pixels_mut() {
            let a = p.a();
            if a > 0 {
                *p = Color32::from_rgba_unmultiplied(122, 189, 182, a);
            }
        }
        let stand_tex = cc
            .egui_ctx
            .load_texture("stand", stand_im, egui::TextureOptions::LINEAR);
        let oem_tex = load("oem", "assets/oem.png");
        let kb = Keyboard::open().ok();
        // Ao abrir, coloca o firmware no modo 0x13 ("software desenha") para
        // que ele pare de aplicar o efeito gravado no firmware (modo 5) —
        // senao os frames 0x12 do app e o modo gravado se sobrepoem (piscando).
        if let Some(k) = &kb {
            k.write_config(0x13, 4, 0, 0, (255, 60, 0));
        }
        let mut app = App {
            kb,
            shared: std::sync::Arc::new(std::sync::Mutex::new(vec![0u8; N_LED * 3])),
            lit: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)),
            stop: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            bg: None,
            eng: Engine::new(),
            page: Page::Home,
            status: String::new(),
            bright: 4,
            t0: std::time::Instant::now(),
            keys_rect: vec![],
            keys_cache: all_keys(),
            drag: None,
            drag_start: None,
            col1: (70, 70, 78),
            col2: (0, 0, 0),
            colv: 255,
            eff_bright: 255,
            eff_speed: 3,
            eff_dir: 1,
            eff_int: 100,
            eff_sel: 1,
            prof_name: String::new(),
            profs: profiles::list(),
            anim: 1.0,
            last_t: 0.0,
            prev_page: Page::Home,
            kb_lit: true,
            cfg_sent: false,
            last_send: std::time::Instant::now(),
            head_tex,
            stand_tex,
            oem_tex,
            edit: false,
            dog_rect: egui::Rect::ZERO,
            dog_uv: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            stand_rect: egui::Rect::ZERO,
            stand_uv: egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        };
        // Restaura o estado por-tecla do fechamento anterior (persistencia
        // propria do app; o firmware nao tem efeito por-tecla).
        if let Some((keys, sel)) = profiles::load_state() {
            for (k, v) in keys {
                app.eng.keys.insert(k, v);
            }
            app.eng.sel = sel;
        }
        // layout de imagens salvo (se existir)
        if let Ok(txt) = std::fs::read_to_string("imagens_layout.json") {
            if let Ok(l) = serde_json::from_str::<ImgLayout>(&txt) {
                app.dog_rect = egui::Rect::from_min_size(
                    egui::pos2(l.dog.x, l.dog.y),
                    egui::vec2(l.dog.w, l.dog.h),
                );
                app.dog_uv = egui::Rect::from_min_max(
                    egui::pos2(l.dog.uv[0], l.dog.uv[1]),
                    egui::pos2(l.dog.uv[2], l.dog.uv[3]),
                );
                app.stand_rect = egui::Rect::from_min_size(
                    egui::pos2(l.stand.x, l.stand.y),
                    egui::vec2(l.stand.w, l.stand.h),
                );
                app.stand_uv = egui::Rect::from_min_max(
                    egui::pos2(l.stand.uv[0], l.stand.uv[1]),
                    egui::pos2(l.stand.uv[2], l.stand.uv[3]),
                );
            }
        }
        // Thread de fundo: continua enviando o ultimo frame a ~10 fps mesmo
        // com o app minimizado (o egui para de chamar ui quando minimizado).
        // Abre seu proprio handle HID (os writes sao independentes).
        if let Ok(k) = Keyboard::open() {
            let shared = app.shared.clone();
            let lit = app.lit.clone();
            let stop = app.stop.clone();
            app.bg = Some(std::thread::spawn(move || loop {
                if stop.load(std::sync::atomic::Ordering::Relaxed) {
                    break;
                }
                if lit.load(std::sync::atomic::Ordering::Relaxed) {
                    // Copia o frame sob o lock e envia FORA do lock: se um
                    // write HID travar, a thread de fundo nao segura o mutex
                    // e a UI (que tambem trava o mutex para renderizar) nao
                    // deadlocka.
                    let f = {
                        let g = shared.lock().unwrap_or_else(|e| e.into_inner());
                        g.clone()
                    };
                    k.send_frame(&f);
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }));
        }
        // nada e enviado na abertura
        app
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        // Teste A: espera a thread de fundo terminar (join) para um frame 0x12
        // nao sair no meio do 0x09, depois 300 ms de silencio e grava o frame.
        if let Some(h) = self.bg.take() {
            let _ = h.join();
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        // Persiste o estado por-tecla (app) antes de gravar a cor no firmware.
        let _ = profiles::save_state(&self.eng.keys, &self.eng.sel);
        if let Some(kb) = self.kb.as_ref() {
            kb.save_colors((self.col1.0 as u8, self.col1.1 as u8, self.col1.2 as u8));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = self.t0.elapsed().as_secs_f64();
        let dt = t - self.last_t;
        self.last_t = t;
        if self.page != self.prev_page {
            self.prev_page = self.page;
            self.anim = 0.0;
        }
        self.anim = (self.anim + dt as f32 * 4.0).min(1.0);
        // keepalive + render: so envia frames com teclado ligado.
        // Throttle ~10 fps: 7 chunks de HID por frame a 60 fps sobrecarregava
        // o firmware e causava piscada.
        if self.kb.is_some() {
            self.lit.store(self.kb_lit, std::sync::atomic::Ordering::Relaxed);
            // renderiza no frame compartilhado; a thread de fundo envia a ~10 fps
            let mut f = self.shared.lock().unwrap_or_else(|e| e.into_inner());
            self.eng.render(t, self.bright, &mut f);
        }
        // redesenho a ~30 fps em vez de 60: metade do trabalho da GPU/CPU
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        ctx.set_visuals(egui::Visuals::dark());

        // ---- central ----
        let central = egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .stroke(Stroke::NONE)
                    .inner_margin(egui::Margin {
                        left: 64,
                        right: 0,
                        top: 0,
                        bottom: 0,
                    }),
            );
        central.show(ui, |ui| {
            // header
            let header = egui::Frame::new()
                .fill(PANEL)
                .inner_margin(8.0)
                .corner_radius(egui::CornerRadius::same(8));
            header.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("HUSKY")
                            .font(orb(18.0))
                            .strong()
                            .color(ACCENT),
                    );
                    ui.label(egui::RichText::new("HTG200 RGB").font(orb(14.0)).color(TXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.status.is_empty() {
                            ui.label(egui::RichText::new(&self.status).color(DIM));
                        }
                    });
                });
            });
            ui.add_space(6.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space((1.0 - self.anim) * 18.0);
                match self.page {
                    Page::Home => self.page_home(ui),
                    Page::Keys => self.page_keys(ui),
                    Page::Prof => self.page_prof(ui),
                }
            });
        });

        // posição padrão na primeira vez
        if self.dog_rect == egui::Rect::ZERO {
            self.dog_rect = egui::Rect::from_min_size(
                egui::pos2(0.0, ui.max_rect().center().y - 350.0),
                egui::vec2(174.0, 700.0),
            );
        }
        if self.stand_rect == egui::Rect::ZERO {
            self.stand_rect = egui::Rect::from_min_size(
                egui::pos2(ui.max_rect().max.x - 560.0, ui.max_rect().center().y - 210.0),
                egui::vec2(420.0, 420.0),
            );
        }

        // cachorro: sempre por cima (sobre a sidebar); silhueta teal só no
        // modo de edição ou na tela Início
        #[allow(deprecated)] let lid = egui::LayerId::new(egui::Order::Debug, egui::Id::new("img_layer"));
        let painter = ctx.layer_painter(lid);
        painter.add(egui::Shape::image(
            self.oem_tex.id(),
            self.dog_rect,
            self.dog_uv,
            Color32::from_white_alpha(200),
        ));
        if self.edit || self.page == Page::Home {
            painter.add(egui::Shape::image(
                self.stand_tex.id(),
                self.stand_rect,
                self.stand_uv,
                Color32::WHITE,
            ));
        }
        if self.edit {
            App::edit_handles(ui, &painter, &mut self.dog_rect, &mut self.dog_uv);
            App::edit_handles(ui, &painter, &mut self.stand_rect, &mut self.stand_uv);

            // botão confirmar
            #[allow(deprecated)] egui::Area::new(egui::Id::new("confirmar"))
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -20.0))
                .show(ui, |ui| {
                    if ui
                        .button(egui::RichText::new("Confirmar").font(orb(14.0)))
                        .clicked()
                    {
                        save_img_layout(self);
                        self.edit = false;
                    }
                });
        }

        // ---- sidebar (Area, desenhada por cima do cachorro) ----
        let sb_h = ui.max_rect().height();
        ctx.layer_painter(ui.layer_id()).add(egui::Shape::rect_filled(
            egui::Rect::from_min_size(ui.max_rect().min, egui::vec2(64.0, sb_h)),
            egui::CornerRadius::ZERO,
            PANEL,
        ));
        #[allow(deprecated)] egui::Area::new(egui::Id::new("sb"))
            .fixed_pos(egui::pos2(0.0, ui.max_rect().min.y))
            .constrain(false)
            .show(ui, |ui| {
            ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.add_space(17.0);
                    ui.add(egui::Image::new((self.head_tex.id(), egui::vec2(30.0, 30.0))));
                });
                ui.add_space(10.0);
                for (p, name) in [
                    (Page::Home, "In\u{ed}cio"),
                    (Page::Keys, "Teclas\n& Luz"),
                    (Page::Prof, "Perfis"),
                ] {
                    let active = self.page == p;
                    let btn = egui::Button::new(
                        egui::RichText::new(name.to_string())
                            .font(orb(13.0))
                            .color(if active { ACCENT } else { TXT }),
                    )
                    .fill(if active { CARD } else { Color32::TRANSPARENT })
                    .min_size(egui::vec2(56.0, 40.0));
                    if ui.add(btn).clicked() {
                        self.page = p;
                    }
                }
            });
    }
}

impl App {
    fn edit_handles(
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        rect: &mut egui::Rect,
        uv: &mut egui::Rect,
    ) {
        // corpo: arrastar para mover
        let body = ui.allocate_rect(*rect, egui::Sense::drag());
        if body.dragged() {
            let d = body.drag_delta();
            rect.min.x += d.x;
            rect.min.y += d.y;
            rect.max.x += d.x;
            rect.max.y += d.y;
        }
        // cantos: redimensionar
        let corners = [
            (egui::pos2(rect.min.x, rect.min.y), 0usize),
            (egui::pos2(rect.max.x, rect.min.y), 1),
            (egui::pos2(rect.min.x, rect.max.y), 2),
            (egui::pos2(rect.max.x, rect.max.y), 3),
        ];
        for (pos, k) in corners {
            let resp = ui.allocate_rect(
                egui::Rect::from_center_size(pos, egui::vec2(14.0, 14.0)),
                egui::Sense::drag(),
            );
            painter.add(egui::Shape::circle_stroke(
                pos,
                6.0,
                egui::Stroke::new(2.0, ACCENT),
            ));
            if resp.dragged() {
                let d = resp.drag_delta();
                match k {
                    0 => {
                        rect.min.x += d.x;
                        rect.min.y += d.y;
                    }
                    1 => {
                        rect.max.x += d.x;
                        rect.min.y += d.y;
                    }
                    2 => {
                        rect.min.x += d.x;
                        rect.max.y += d.y;
                    }
                    _ => {
                        rect.max.x += d.x;
                        rect.max.y += d.y;
                    }
                }
            }
        }
        // bordas: corte (ajusta uv)
        let edges = [
            (egui::pos2(rect.min.x, rect.center().y), 0usize),
            (egui::pos2(rect.max.x, rect.center().y), 1),
            (egui::pos2(rect.center().x, rect.min.y), 2),
            (egui::pos2(rect.center().x, rect.max.y), 3),
        ];
        for (pos, k) in edges {
            let resp = ui.allocate_rect(
                egui::Rect::from_center_size(pos, egui::vec2(14.0, 14.0)),
                egui::Sense::drag(),
            );
            painter.add(egui::Shape::circle_stroke(
                pos,
                5.0,
                egui::Stroke::new(2.0, Color32::from_rgb(255, 120, 60)),
            ));
            if resp.dragged() {
                let d = resp.drag_delta();
                match k {
                    0 => uv.min.x = (uv.min.x + d.x / rect.width()).clamp(0.0, 1.0),
                    1 => uv.max.x = (uv.max.x + d.x / rect.width()).clamp(0.0, 1.0),
                    2 => uv.min.y = (uv.min.y + d.y / rect.height()).clamp(0.0, 1.0),
                    _ => uv.max.y = (uv.max.y + d.y / rect.height()).clamp(0.0, 1.0),
                }
            }
        }
    }
}

impl App {
    fn page_home(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.label(
                egui::RichText::new("HUSKY HTG200")
                    .font(orb(28.0))
                    .strong()
                    .color(ACCENT),
            );
            ui.label(egui::RichText::new("Teclado mec\u{e2}nico ABNT2 \u{2014} 104 teclas \u{2014} RGB").color(DIM));
            ui.add_space(20.0);
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("Ir para Teclas & Luz").font(orb(14.0)),
                    ),
                )
                .clicked()
            {
                self.page = Page::Keys;
            }
            if ui
                .add(egui::Button::new(
                    egui::RichText::new("Ir para Perfis").font(orb(14.0)),
                ))
                .clicked()
            {
                self.page = Page::Prof;
            }
        });
    }

    fn page_keys(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Tudo").clicked() {
                self.eng.sel = (0..N_LED as i32).filter(|i| !(17..=20).contains(i)).collect();
            }
            if ui.button("Nenhum").clicked() { self.eng.sel.clear(); }
            if ui.button("Inverter").clicked() {
                let s: std::collections::HashSet<i32> =
                    (0..N_LED as i32).filter(|i| !(17..=20).contains(i) && !self.eng.sel.contains(i)).collect();
                self.eng.sel = s;
            }
            ui.label(egui::RichText::new(format!("{} teclas", self.eng.sel.len())).color(ACCENT));
        });
        self.keyboard_view(ui);
        self.effects_panel(ui);
    }

    fn ensure_cfg(&mut self) {
        if !self.cfg_sent {
            self.cfg_sent = true;
            if let Some(kb) = &self.kb {
                kb.write_config(0x13, self.bright, 0, 0, (255, 60, 0));
            }
        }
    }

    fn effects_panel(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_height();
        let cols = 4;
        let card_h = (avail / 5.0).min(80.0);
        egui::Grid::new("ef")
            .min_col_width((ui.available_width() - 48.0 - 12.0) / cols as f32)
            .show(ui, |ui| {
                for (i, (eid, name)) in EFFECTS.iter().enumerate() {
                    let card = egui::Frame::new()
                        .fill(CARD)
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(4.0);
                    card.show(ui, |ui| {
                        ui.set_min_size(egui::vec2(ui.available_width(), card_h));
                        ui.horizontal(|ui| {
                            let (r, g, b) = match *eid {
                                8 => { let (r, g, b) = crate::effects::hsv_rgb(
                                    (self.t0.elapsed().as_secs_f64() * 90.0) as f32, 1.0, 1.0); (r, g, b) }
                                _ => { let (r, g, b) = crate::effects::hsv_rgb(
                                    (*eid as f32 * 360.0 / EFFECTS.len() as f32) % 360.0, 0.85, 1.0); (r, g, b) }
                            };
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(r, g, b));
                            ui.label(egui::RichText::new(*name).color(TXT));
                        });
                        if ui.button("Aplicar").clicked() {
                            self.ensure_cfg();
                            self.eff_sel = *eid;
                            let sel: Vec<i32> = self.eng.sel.iter().cloned().collect();
                            self.eng.apply(&sel, |st| {
                                st.effect = *eid;
                                st.on = true;
                                st.color = (self.col1.0 as u8, self.col1.1 as u8, self.col1.2 as u8);
                                st.color2 = (self.col2.0 as u8, self.col2.1 as u8, self.col2.2 as u8);
                                st.bright = self.eff_bright as u8;
                                st.speed = self.eff_speed as u8;
                                st.dir = self.eff_dir;
                                st.intensity = self.eff_int as u8;
                            });
                        }
                    });
                    if (i + 1) % cols == 0 { ui.end_row(); }
                }
            });
        // controles do efeito selecionado
        let ctrl = egui::Frame::new()
            .fill(PANEL)
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(8.0);
        ctrl.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Controles do efeito")
                    .font(orb(14.0))
                    .color(ACCENT)
                    .strong(),
            );
            ui.horizontal(|ui| {
                gradient_picker(ui, &mut self.col1, &mut self.colv);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    slider_modern(ui, "Valor", &mut self.colv, 0..=255);
                    let sw = ui
                        .allocate_exact_size(egui::vec2(40.0, 24.0), egui::Sense::hover())
                        .0;
                    ui.painter().rect_filled(
                        sw,
                        4.0,
                        Color32::from_rgb(self.col1.0 as u8, self.col1.1 as u8, self.col1.2 as u8),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "#{:02X}{:02X}{:02X}",
                            self.col1.0, self.col1.1, self.col1.2
                        ))
                        .color(DIM),
                    );
                });
            });
            ui.horizontal(|ui| {
                slider_modern(ui, "Brilho", &mut self.eff_bright, 0..=255);
                ui.add_space(8.0);
                slider_modern(ui, "Vel.", &mut self.eff_speed, 1..=5);
                ui.add_space(8.0);
                slider_modern(ui, "Dir.", &mut self.eff_dir, -1..=1);
                ui.add_space(8.0);
                slider_modern(ui, "Intens.", &mut self.eff_int, 0..=100);
            });
            if ui.button("Aplicar aos selecionados").clicked() {
                let sel: Vec<i32> = self.eng.sel.iter().cloned().collect();
                self.eng.apply(&sel, |st| {
                    st.effect = self.eff_sel;
                    st.on = true;
                    st.color = (self.col1.0 as u8, self.col1.1 as u8, self.col1.2 as u8);
                    st.color2 = (self.col2.0 as u8, self.col2.1 as u8, self.col2.2 as u8);
                    st.bright = self.eff_bright as u8;
                    st.speed = self.eff_speed as u8;
                    st.dir = self.eff_dir;
                    st.intensity = self.eff_int as u8;
                });
            }
        });
    }

    fn page_prof(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Perfis")
                .font(orb(16.0))
                .strong()
                .color(ACCENT),
        );
        let mut load: Option<String> = None;
        for p in self.profs.iter() {
            if ui.button(p).clicked() {
                load = Some(p.clone());
            }
        }
        if let Some(p) = load {
            if let Some(prof) = profiles::load(&p) {
                for (k, v) in prof.keys {
                    if let Ok(idx) = k.parse::<i32>() {
                        let st = self.eng.keys.entry(idx).or_default();
                        st.color = (v.color[0], v.color[1], v.color[2]);
                        st.color2 = (v.color2[0], v.color2[1], v.color2[2]);
                        st.effect = v.effect;
                        st.on = v.on;
                        st.bright = v.bright;
                        st.speed = v.speed;
                        st.dir = v.dir;
                        st.intensity = v.intensity;
                        st.bg = (v.bg[0], v.bg[1], v.bg[2]);
                    }
                }
                self.status = format!("Perfil {p} carregado");
            }
        }
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.prof_name);
            if ui.button("Salvar").clicked() {
                let keys: std::collections::HashMap<String, profiles::ProfileKey> =
                    self.eng.keys.iter().filter_map(|(k, v)| {
                        Some((
                            k.to_string(),
                            profiles::ProfileKey {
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
                    }).collect();
                let _ = profiles::save(&self.prof_name, &profiles::Profile { keys });
                self.profs = profiles::list();
            }
        });
    }

    fn keyboard_view(&mut self, ui: &mut egui::Ui) {
        let av = ui.available_size();
        let (aw, ah) = (av.x, av.y);
        let u = (aw / 24.0).min(ah / 6.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(aw, ah), egui::Sense::click_and_drag());
        let painter = ui.painter();
        let y0 = rect.min.y + (ah - 6.0 * u) / 2.0;
        self.keys_rect.clear();
        let keys = &self.keys_cache;
        for k in keys.iter() {
            let x = rect.min.x + k.x * u;
            let y = y0 + k.y * u;
            let w = k.w * u;
            let h = k.h * u;
            let krect = Rect::from_min_size(Pos2::new(x, y), egui::vec2(w - 2.0, h - 2.0));
            let led = k.led;
            let col = if led >= 0 {
                let f = self.shared.lock().unwrap_or_else(|e| e.into_inner());
                let i = led as usize;
                if i * 3 + 2 < f.len() {
                    Color32::from_rgb(f[i * 3], f[i * 3 + 1], f[i * 3 + 2])
                } else { Color32::from_rgb(26, 26, 26) }
            } else { Color32::from_rgb(26, 26, 26) };
            let sel = self.eng.sel.contains(&led);
            painter.rect_filled(krect, 3.0, col);
            painter.rect_stroke(krect, 3.0, Stroke::new(1.0, Color32::from_rgb(15, 16, 20)), StrokeKind::Middle);
            if sel {
                painter.rect_stroke(krect, 3.0, Stroke::new(1.5, ACCENT), StrokeKind::Middle);
            }
            let lum = col.r() as f32 * 0.3 + col.g() as f32 * 0.59 + col.b() as f32 * 0.11;
            let tcol = if lum > 120.0 { Color32::from_rgb(20, 20, 24) } else { TXT };
            painter.text(
                krect.center(),
                egui::Align2::CENTER_CENTER,
                k.name,
                egui::FontId::proportional((u * 0.28).min(14.0)),
                tcol,
            );
            self.keys_rect.push((krect, led));
        }
        // clique/selecao
        if resp.clicked() {
            if let Some(click_pos) = resp.interact_pointer_pos() {
            for (krect, led) in &self.keys_rect {
                if krect.contains(click_pos) {
                    if resp.dragged() {
                        // retangulo: nada aqui, simples
                    } else if ui.input(|i| i.modifiers.shift) {
                        // range simples: ignora
                    } else {
                        if self.eng.sel.contains(led) {
                            self.eng.sel.remove(led);
                        } else {
                            self.eng.sel.insert(*led);
                        }
                    }
                }
            }
            }
        }
        // retangulo de selecao (drag)
        if resp.drag_started() {
            self.drag_start = resp.interact_pointer_pos();
        }
        if let Some(p) = resp.interact_pointer_pos() {
            if let Some(s) = self.drag_start {
                self.drag = Some((s, p));
            }
        }
        if resp.drag_stopped() {
            if let Some((s, e)) = self.drag.take() {
                let r = Rect::from_two_pos(s, e);
                let add = ui.input(|i| i.modifiers.ctrl);
                if !add {
                    self.eng.sel.clear();
                }
                for (krect, led) in &self.keys_rect {
                    if r.intersects(*krect) {
                        self.eng.sel.insert(*led);
                    }
                }
            }
            self.drag_start = None;
        }
        if let Some((s, e)) = self.drag {
            let r = Rect::from_two_pos(s, e);
            painter.rect_stroke(r, 0.0, Stroke::new(1.0, ACCENT), StrokeKind::Middle);
        }
    }
}

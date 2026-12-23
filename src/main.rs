mod art;
mod effects;
mod layout;
mod profiles;
mod transport;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    // log de crash: qualquer panic vai para husky_crash.log ao lado do exe
    std::panic::set_hook(Box::new(|info| {
        let path = std::env::current_exe()
            .ok()
            .map(|p| p.with_file_name("husky_crash.log"))
            .unwrap_or_else(|| std::path::PathBuf::from("husky_crash.log"));
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "[{}] PANIC: {}", chrono_like(), info);
        }
    }));
    let opts = eframe::NativeOptions {
        // backend wgpu: o driver OpenGL da AMD (atio6axx.dll) crashava o app
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("HUSKY HTG200 RGB"),
        ..Default::default()
    };
    eframe::run_native(
        "HUSKY HTG200 RGB",
        opts,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    )
}

fn chrono_like() -> String {
    use std::time::SystemTime;
    let d = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("epoch={d}")
}
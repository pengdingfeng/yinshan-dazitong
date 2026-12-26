mod app;
mod content;
mod engine;
mod store;
mod ui;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon_256.png"))
        .expect("内置应用图标应可解析");
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("银山打字通 · Mac 打字练习")
            .with_inner_size([1140.0, 780.0])
            .with_min_inner_size([1040.0, 720.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "银山打字通",
        options,
        Box::new(|cc| Ok(Box::new(app::DaziApp::new(cc)))),
    )
}

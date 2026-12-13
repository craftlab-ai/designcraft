use designcraft_ui_egui::DesignCraftApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 740.0])
            .with_min_inner_size([960.0, 600.0])
            .with_title("DesignCraft — AI-Native Infinite Canvas Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "DesignCraft — AI-Native Infinite Canvas Studio",
        options,
        Box::new(|cc| Ok(Box::new(DesignCraftApp::new(cc)))),
    )
}

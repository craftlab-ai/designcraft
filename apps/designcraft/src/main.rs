use designcraft_ui_egui::DesignCraftApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "DesignCraft",
        options,
        Box::new(|_cc| Ok(Box::new(DesignCraftApp::default()))),
    )
}

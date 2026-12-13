mod app;
mod theme;

use app::MorseApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 680.0])
            .with_min_inner_size([560.0, 560.0])
            .with_title("Ferris Morse"),
        ..Default::default()
    };

    eframe::run_native(
        "Ferris Morse",
        options,
        Box::new(|_creation_context| Ok(Box::<MorseApp>::default())),
    )
}

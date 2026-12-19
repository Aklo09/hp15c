//! Front end of the HP-15C emulator, for the desktop and for the browser.
//!
//! The app draws the calculator and a side panel with the machine state, and forwards
//! key presses to `hp15c-core`. All calculator behaviour lives in the core. The desktop
//! and the browser run the same app; only the start differs.

mod app;
mod display;
mod fonts;
mod keyboard;
mod panel;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("HP-15C")
            .with_inner_size([1040.0, 640.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "HP-15C",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

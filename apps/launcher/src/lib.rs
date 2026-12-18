//! Quedado Launcher: la pantalla de inicio de la suite, en texto puro.
//!
//! Sin iconos, sin widgets y sin recientes: una lista de apps que se abre al
//! instante y se busca escribiendo. Poca RAM, pocos datos, cero rastreo.

pub mod ajustes;
pub mod android;
pub mod app;

use eframe::egui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn native_options() -> eframe::NativeOptions {
    #[cfg(not(target_os = "android"))]
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([360.0, 760.0])
        .with_min_inner_size([320.0, 480.0])
        .with_title("Quedado Launcher");
    #[cfg(target_os = "android")]
    let viewport = egui::ViewportBuilder::default();

    eframe::NativeOptions {
        viewport,
        ..Default::default()
    }
}

/// Arranca el launcher en escritorio.
pub fn run() -> eframe::Result {
    eframe::run_native(
        "Quedado Launcher",
        native_options(),
        Box::new(|cc| Ok(Box::new(app::LauncherApp::new(cc)) as Box<dyn eframe::App>)),
    )
}

/// Punto de entrada Android.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        nucleo::paths::set_android_files(dir);
    }
    nucleo::android::guardar_actividad(app.activity_as_ptr());
    nucleo::android::guardar_app(app.clone());
    let mut opts = native_options();
    opts.android_app = Some(app);
    if let Err(e) = eframe::run_native(
        "Quedado Launcher",
        opts,
        Box::new(|cc| Ok(Box::new(app::LauncherApp::new(cc)) as Box<dyn eframe::App>)),
    ) {
        eprintln!("quedado-launcher: no pude arrancar: {e}");
    }
}

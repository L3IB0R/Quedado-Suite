//! Rutas de datos, conscientes de la plataforma.
//!
//! En Android usamos el almacenamiento privado de la app (que el sistema nos
//! entrega al arrancar); en escritorio, `~/QuedadoSuite/<app>`.

use std::path::PathBuf;

#[cfg(target_os = "android")]
static ANDROID_FILES: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Registra el directorio interno de la app en Android (`.../files`).
#[cfg(target_os = "android")]
pub fn set_android_files(dir: PathBuf) {
    let _ = ANDROID_FILES.set(dir);
}

/// Raíz de datos de una app de la suite.
pub fn data_root(app: &str) -> PathBuf {
    #[cfg(target_os = "android")]
    if let Some(dir) = ANDROID_FILES.get() {
        return dir.join(app);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("QuedadoSuite").join(app)
}

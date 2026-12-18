//! Puente con Android: guarda la actividad y la aplicación para el resto
//! de llamadas JNI y para pedir cosas al hilo de interfaz de Java.
//!
//! En escritorio este módulo no hace nada; cada app de la suite lo ignora.

#[cfg(target_os = "android")]
mod imp {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicPtr, Ordering};
    use std::sync::{Mutex, OnceLock};

    use android_activity::AndroidApp;
    use anyhow::{Result, anyhow, bail};
    use jni::objects::JObject;
    use jni::{JNIEnv, JavaVM};

    /// La actividad de Android. `ndk_context` guarda la *Application*, no la
    /// actividad, así que copiamos esta de `AndroidApp::activity_as_ptr()`.
    static ACTIVIDAD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

    /// Copia de `AndroidApp` para pedir cosas al hilo de interfaz de Java
    /// (la ventana de Android solo se puede tocar desde ese hilo).
    static APP: OnceLock<Mutex<Option<AndroidApp>>> = OnceLock::new();

    /// Guarda la actividad para el resto de llamadas JNI.
    pub fn guardar_actividad(ptr: *mut c_void) {
        ACTIVIDAD.store(ptr, Ordering::Release);
    }

    /// Guarda la aplicación de Android para el resto de llamadas.
    pub fn guardar_app(app: AndroidApp) {
        let slot = APP.get_or_init(|| Mutex::new(None));
        *slot.lock().unwrap() = Some(app);
    }

    /// Ejecuta `f` con un `JNIEnv` adjunto al hilo actual y la actividad.
    pub fn con_actividad<T, F>(f: F) -> Result<T>
    where
        F: FnOnce(&mut JNIEnv, &JObject) -> Result<T>,
    {
        let ctx = ndk_context::android_context();
        // SAFETY: ndk-context guarda la JavaVM que android-activity registró
        // al arrancar; sigue viva mientras viva la app.
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }
            .map_err(|e| anyhow!("no pude tomar la JavaVM: {e}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| anyhow!("JNI: no pude adjuntar el hilo: {e}"))?;
        let ptr = ACTIVIDAD.load(Ordering::Acquire);
        if ptr.is_null() {
            bail!("sin actividad de Android");
        }
        // SAFETY: es el jobject global que android-activity nos dio y no lo
        // liberamos (JObject no suelta referencias globales al dropearse).
        let actividad = unsafe { JObject::from_raw(ptr.cast()) };
        f(&mut env, &actividad)
    }

    /// Programa `f` para que corra en el hilo de interfaz de Java.
    ///
    /// Dentro de `f` no toques `AndroidApp`: sus cerrojos internos pueden
    /// estar tomados por el bucle de eventos y colgar el hilo de interfaz.
    pub fn con_hilo_interfaz<F>(f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let app = APP.get().and_then(|slot| slot.lock().unwrap().clone());
        if let Some(app) = app {
            app.run_on_java_main_thread(Box::new(f));
        }
    }
}

#[cfg(target_os = "android")]
pub use imp::*;

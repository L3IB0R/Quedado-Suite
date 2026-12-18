//! Puente con Android del launcher: listar apps instaladas y abrirlas,
//! además de atajos a la información de cada app y a los ajustes.
//!
//! En escritorio se leen los `.desktop` del sistema para poder probar la
//! interfaz sin teléfono.

/// Una app que aparece en el cajón: nombre visible y qué actividad abrir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub nombre: String,
    pub paquete: String,
    pub actividad: String,
}

#[cfg(target_os = "android")]
mod imp {
    use anyhow::{Result, bail};
    use jni::JNIEnv;
    use jni::objects::{JString, JValue};
    use nucleo::android::con_actividad;

    use super::App;

    /// Si quedó una excepción de Java pendiente, la describe y la limpia.
    /// Es importante limpiarla: el hilo se reutiliza entre fotogramas.
    fn excepcion_pendiente(env: &mut JNIEnv) -> Option<String> {
        if !env.exception_check().unwrap_or(false) {
            return None;
        }
        let detalle = env.exception_occurred().ok().and_then(|ex| {
            let valor = env
                .call_method(&ex, "toString", "()Ljava/lang/String;", &[])
                .ok()?;
            let texto = valor.l().ok()?;
            if texto.is_null() {
                return None;
            }
            env.get_string(&texto.into()).ok().map(String::from)
        });
        let _ = env.exception_clear();
        Some(detalle.unwrap_or_else(|| "excepción de Java".into()))
    }

    /// Ejecuta una llamada JNI y la convierte en `anyhow`, adjuntando el
    /// detalle de la excepción de Java si la hubo.
    fn jni<T>(env: &mut JNIEnv, r: jni::errors::Result<T>) -> Result<T> {
        match r {
            Ok(v) => Ok(v),
            Err(e) => match excepcion_pendiente(env) {
                Some(detalle) => bail!("{e}: {detalle}"),
                None => Err(e.into()),
            },
        }
    }

    /// Lanza una intención implícita (`acción` y, si hay, un `data`).
    fn lanzar(accion: &str, data: Option<String>) -> Result<()> {
        con_actividad(move |env, actividad| {
            let accion_j = env.new_string(accion)?;
            let intencion = {
                let resultado = {
                    env.new_object(
                        "android/content/Intent",
                        "(Ljava/lang/String;)V",
                        &[JValue::Object(&accion_j)],
                    )
                };
                jni(env, resultado)?
            };
            if let Some(data) = data {
                let texto = env.new_string(data)?;
                let uri = {
                    let resultado = {
                        env.call_static_method(
                            "android/net/Uri",
                            "parse",
                            "(Ljava/lang/String;)Landroid/net/Uri;",
                            &[JValue::Object(&texto)],
                        )
                    };
                    jni(env, resultado)?
                }
                .l()?;
                {
                    let resultado = {
                        env.call_method(
                            &intencion,
                            "setData",
                            "(Landroid/net/Uri;)Landroid/content/Intent;",
                            &[JValue::Object(&uri)],
                        )
                    };
                    jni(env, resultado)?
                };
            }
            // FLAG_ACTIVITY_NEW_TASK: lo lanzamos fuera de una tarea propia.
            {
                let resultado = {
                    env.call_method(
                        &intencion,
                        "addFlags",
                        "(I)Landroid/content/Intent;",
                        &[JValue::Int(0x1000_0000)],
                    )
                };
                jni(env, resultado)?
            };
            {
                let resultado = {
                    env.call_method(
                        actividad,
                        "startActivity",
                        "(Landroid/content/Intent;)V",
                        &[JValue::Object(&intencion)],
                    )
                };
                jni(env, resultado)?
            };
            Ok(())
        })
    }

    /// Apps con icono en el cajón, una entrada por actividad principal.
    pub fn listar_apps() -> Vec<App> {
        match listar_apps_jni() {
            Ok(apps) => apps,
            Err(e) => {
                eprintln!("[launcher] no pude listar apps: {e:#}");
                Vec::new()
            }
        }
    }

    fn listar_apps_jni() -> Result<Vec<App>> {
        con_actividad(|env, actividad| {
            // Marco local: hay muchas referencias (una app = varias) y el
            // hilo se reutiliza; así se liberan todas al terminar.
            env.with_local_frame(64, |env| {
                let gestor = {
                    let resultado = {
                        env.call_method(
                            actividad,
                            "getPackageManager",
                            "()Landroid/content/pm/PackageManager;",
                            &[],
                        )
                    };
                    jni(env, resultado)?
                }
                .l()?;
                let accion = env.new_string("android.intent.action.MAIN")?;
                let intencion = {
                    let resultado = {
                        env.new_object(
                            "android/content/Intent",
                            "(Ljava/lang/String;)V",
                            &[JValue::Object(&accion)],
                        )
                    };
                    jni(env, resultado)?
                };
                let categoria = env.new_string("android.intent.category.LAUNCHER")?;
                {
                    let resultado = {
                        env.call_method(
                            &intencion,
                            "addCategory",
                            "(Ljava/lang/String;)Landroid/content/Intent;",
                            &[JValue::Object(&categoria)],
                        )
                    };
                    jni(env, resultado)?
                };
                let lista = {
                    let resultado = {
                        env.call_method(
                            &gestor,
                            "queryIntentActivities",
                            "(Landroid/content/Intent;I)Ljava/util/List;",
                            &[JValue::Object(&intencion), JValue::Int(0)],
                        )
                    };
                    jni(env, resultado)?
                }
                .l()?;
                let total = {
                    let resultado = env.call_method(&lista, "size", "()I", &[]);
                    jni(env, resultado)?
                }
                .i()?;
                let propio = {
                    let resultado = {
                        env.call_method(actividad, "getPackageName", "()Ljava/lang/String;", &[])
                    };
                    jni(env, resultado)?
                }
                .l()?;
                let propio = {
                    let propio_j: JString = propio.into();
                    let resultado = env.get_string(&propio_j);
                    jni(env, resultado).map(|s| s.to_string_lossy().into_owned())?
                };
                let mut apps = Vec::with_capacity(total as usize);
                for i in 0..total {
                    let info = {
                        let resultado = {
                            env.call_method(
                                &lista,
                                "get",
                                "(I)Ljava/lang/Object;",
                                &[JValue::Int(i)],
                            )
                        };
                        jni(env, resultado)?
                    }
                    .l()?;
                    let actividad_info = {
                        let resultado = {
                            env.get_field(
                                &info,
                                "activityInfo",
                                "Landroid/content/pm/ActivityInfo;",
                            )
                        };
                        jni(env, resultado)?
                    }
                    .l()?;
                    let paquete = {
                        let resultado =
                            { env.get_field(&actividad_info, "packageName", "Ljava/lang/String;") };
                        jni(env, resultado)?
                    }
                    .l()?;
                    let paquete = {
                        let paquete_j: JString = paquete.into();
                        let resultado = env.get_string(&paquete_j);
                        jni(env, resultado).map(|s| s.to_string_lossy().into_owned())?
                    };
                    if paquete == propio {
                        continue;
                    }
                    let clase = {
                        let resultado =
                            { env.get_field(&actividad_info, "name", "Ljava/lang/String;") };
                        jni(env, resultado)?
                    }
                    .l()?;
                    let clase = {
                        let clase_j: JString = clase.into();
                        let resultado = env.get_string(&clase_j);
                        jni(env, resultado).map(|s| s.to_string_lossy().into_owned())?
                    };
                    let app_info = {
                        let resultado = {
                            env.get_field(
                                &actividad_info,
                                "applicationInfo",
                                "Landroid/content/pm/ApplicationInfo;",
                            )
                        };
                        jni(env, resultado)?
                    }
                    .l()?;
                    let etiqueta = {
                        let resultado = {
                            env.call_method(
                                &gestor,
                                "getApplicationLabel",
                                "(Landroid/content/pm/ApplicationInfo;)Ljava/lang/CharSequence;",
                                &[JValue::Object(&app_info)],
                            )
                        };
                        jni(env, resultado)?
                    }
                    .l()?;
                    let nombre = if etiqueta.is_null() {
                        paquete.clone()
                    } else {
                        let texto = {
                            let resultado = {
                                env.call_method(&etiqueta, "toString", "()Ljava/lang/String;", &[])
                            };
                            jni(env, resultado)?
                        }
                        .l()?;
                        {
                            let texto_j: JString = texto.into();
                            let resultado = env.get_string(&texto_j);
                            jni(env, resultado).map(|s| s.to_string_lossy().into_owned())?
                        }
                    };
                    apps.push(App {
                        nombre,
                        paquete,
                        actividad: clase,
                    });
                }
                Ok(apps)
            })
        })
    }

    /// Abre la app indicada.
    pub fn abrir_app(app: &App) -> Result<()> {
        let paquete = app.paquete.clone();
        let clase = app.actividad.clone();
        con_actividad(move |env, actividad| {
            let paquete_j = env.new_string(paquete)?;
            let clase_j = env.new_string(clase)?;
            let componente = {
                let resultado = {
                    env.new_object(
                        "android/content/ComponentName",
                        "(Ljava/lang/String;Ljava/lang/String;)V",
                        &[JValue::Object(&paquete_j), JValue::Object(&clase_j)],
                    )
                };
                jni(env, resultado)?
            };
            let intencion = {
                let resultado = { env.new_object("android/content/Intent", "()V", &[]) };
                jni(env, resultado)?
            };
            {
                let resultado = {
                    env.call_method(
                        &intencion,
                        "setComponent",
                        "(Landroid/content/ComponentName;)Landroid/content/Intent;",
                        &[JValue::Object(&componente)],
                    )
                };
                jni(env, resultado)?
            };
            {
                let resultado = {
                    env.call_method(
                        &intencion,
                        "addFlags",
                        "(I)Landroid/content/Intent;",
                        &[JValue::Int(0x1000_0000)],
                    )
                };
                jni(env, resultado)?
            };
            {
                let resultado = {
                    env.call_method(
                        actividad,
                        "startActivity",
                        "(Landroid/content/Intent;)V",
                        &[JValue::Object(&intencion)],
                    )
                };
                jni(env, resultado)?
            };
            Ok(())
        })
    }

    /// Pantalla de información de la app.
    pub fn info_app(app: &App) -> Result<()> {
        lanzar(
            "android.settings.APPLICATION_DETAILS_SETTINGS",
            Some(format!("package:{}", app.paquete)),
        )
    }

    /// Diálogo del sistema para desinstalar.
    pub fn desinstalar_app(app: &App) -> Result<()> {
        lanzar(
            "android.intent.action.DELETE",
            Some(format!("package:{}", app.paquete)),
        )
    }

    /// Ajustes del sistema.
    pub fn ajustes_sistema() -> Result<()> {
        lanzar("android.settings.SETTINGS", None)
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    use anyhow::{Result, bail};

    use super::App;

    /// En escritorio leemos los `.desktop` del sistema para tener una lista
    /// real con la que probar la interfaz.
    pub fn listar_apps() -> Vec<App> {
        let mut apps = Vec::new();
        for dir in ["/usr/share/applications", "/usr/local/share/applications"] {
            let Ok(entradas) = std::fs::read_dir(dir) else {
                continue;
            };
            for entrada in entradas.flatten() {
                let ruta = entrada.path();
                if ruta.extension().and_then(|e| e.to_str()) != Some("desktop") {
                    continue;
                }
                let Ok(texto) = std::fs::read_to_string(&ruta) else {
                    continue;
                };
                let mut nombre = None;
                let mut oculta = false;
                for linea in texto.lines() {
                    if let Some(v) = linea.strip_prefix("Name=") {
                        nombre = Some(v.trim().to_string());
                    }
                    if linea.trim() == "NoDisplay=true" || linea.trim() == "Hidden=true" {
                        oculta = true;
                    }
                }
                if oculta {
                    continue;
                }
                if let Some(nombre) = nombre {
                    let id = ruta
                        .file_stem()
                        .and_then(|e| e.to_str())
                        .unwrap_or("app")
                        .to_string();
                    apps.push(App {
                        nombre,
                        paquete: format!("escritorio.{id}"),
                        actividad: String::new(),
                    });
                }
            }
        }
        apps
    }

    pub fn abrir_app(_app: &App) -> Result<()> {
        bail!("las apps solo se abren en el teléfono")
    }

    pub fn info_app(_app: &App) -> Result<()> {
        bail!("la información de la app solo existe en Android")
    }

    pub fn desinstalar_app(_app: &App) -> Result<()> {
        bail!("desinstalar solo existe en Android")
    }

    pub fn ajustes_sistema() -> Result<()> {
        bail!("los ajustes de Android solo existen en el teléfono")
    }
}

pub use imp::*;

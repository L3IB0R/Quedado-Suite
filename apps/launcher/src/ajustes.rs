//! Ajustes persistentes del launcher: tema, letra, buscador y fijadas.

use std::path::PathBuf;

use nucleo::tema::Tema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub tema: Tema,
    pub letra: f32,
    pub mono: bool,
    /// Mostrar el buscador encima de la lista.
    pub busqueda: bool,
    /// Ofrecer «Desinstalar» en el menú de cada app (apagado por defecto:
    /// primero se pide confirmación en la app y luego pregunta el sistema).
    pub mostrar_desinstalar: bool,
    /// Paquetes fijados arriba, en orden.
    pub favoritos: Vec<String>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            tema: Tema::Menta,
            letra: 17.0,
            mono: false,
            busqueda: true,
            mostrar_desinstalar: false,
            favoritos: Vec::new(),
        }
    }
}

fn ruta() -> PathBuf {
    nucleo::paths::data_root("launcher").join("ajustes.json")
}

impl Ajustes {
    pub fn cargar() -> Self {
        std::fs::read_to_string(ruta())
            .ok()
            .map(|texto| Self::desde_json(&texto))
            .unwrap_or_default()
    }

    pub fn desde_json(texto: &str) -> Self {
        let mut ajustes: Self = serde_json::from_str(texto).unwrap_or_default();
        ajustes.letra = ajustes.letra.clamp(13.0, 32.0);
        ajustes
    }

    pub fn guardar(&self) {
        let ruta = ruta();
        if let Some(dir) = ruta.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(texto) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(ruta, texto);
        }
    }

    pub fn fijada(&self, paquete: &str) -> bool {
        self.favoritos.iter().any(|f| f == paquete)
    }

    /// Fija o quita una app. Devuelve `true` si quedó fijada.
    pub fn alternar_fijada(&mut self, paquete: &str) -> bool {
        if let Some(i) = self.favoritos.iter().position(|f| f == paquete) {
            self.favoritos.remove(i);
            false
        } else {
            self.favoritos.push(paquete.to_string());
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_vacio_o_roto_usa_los_valores_por_defecto() {
        let a = Ajustes::desde_json("{}");
        assert_eq!(a, Ajustes::default());
        let a = Ajustes::desde_json("esto no es json");
        assert_eq!(a, Ajustes::default());
    }

    #[test]
    fn desinstalar_apagado_por_defecto_y_compatible_con_ajustes_viejos() {
        assert!(!Ajustes::default().mostrar_desinstalar);
        // Un ajustes.json de la 0.1.1 (sin el campo) debe leerlo apagado.
        let viejo =
            r#"{"tema":"sepia","letra":17.0,"mono":false,"busqueda":true,"favoritos":["org.a"]}"#;
        let a = Ajustes::desde_json(viejo);
        assert!(!a.mostrar_desinstalar);
        assert_eq!(a.tema, Tema::Sepia);
        assert!(a.fijada("org.a"));
    }

    #[test]
    fn desinstalar_ida_y_vuelta() {
        let a = Ajustes {
            mostrar_desinstalar: true,
            ..Default::default()
        };
        let texto = serde_json::to_string(&a).unwrap();
        assert!(Ajustes::desde_json(&texto).mostrar_desinstalar);
    }

    #[test]
    fn letra_fuera_de_rango_se_limita() {
        assert_eq!(Ajustes::desde_json(r#"{"letra": 99}"#).letra, 32.0);
        assert_eq!(Ajustes::desde_json(r#"{"letra": 2}"#).letra, 13.0);
    }

    #[test]
    fn ida_y_vuelta_y_favoritos() {
        let mut a = Ajustes {
            tema: Tema::Sepia,
            ..Default::default()
        };
        assert!(a.alternar_fijada("org.example.a"));
        assert!(a.fijada("org.example.a"));
        assert!(!a.alternar_fijada("org.example.a"));
        let texto = serde_json::to_string(&a).unwrap();
        assert_eq!(Ajustes::desde_json(&texto), a);
    }
}

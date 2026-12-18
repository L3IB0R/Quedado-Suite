//! Temas de la suite: seis paletas con contraste AA y su aplicación a egui.

use egui::{Color32, Stroke};

/// Los seis temas de la suite. Se guardan en `ajustes.json` en minúsculas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tema {
    #[default]
    Menta,
    Papel,
    Sepia,
    AltoContraste,
    NocheOled,
    AzulNoche,
}

impl Tema {
    pub const TODOS: [Tema; 6] = [
        Tema::Menta,
        Tema::Papel,
        Tema::Sepia,
        Tema::AltoContraste,
        Tema::NocheOled,
        Tema::AzulNoche,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Tema::Menta => "Menta",
            Tema::Papel => "Papel",
            Tema::Sepia => "Sepia",
            Tema::AltoContraste => "Alto contraste",
            Tema::NocheOled => "Noche OLED",
            Tema::AzulNoche => "Azul noche",
        }
    }

    pub fn es_oscuro(self) -> bool {
        !matches!(self, Tema::Papel | Tema::Sepia)
    }

    /// Colores del tema. Todos los pares texto/fondo cumplen AA (≥ 4,5:1).
    pub fn paleta(self) -> Paleta {
        match self {
            Tema::Menta => Paleta {
                fondo: Color32::from_rgb(15, 18, 17),
                barra: Color32::from_rgb(22, 28, 26),
                campo: Color32::from_rgb(10, 13, 12),
                texto: Color32::from_rgb(230, 232, 228),
                tenue: Color32::from_rgb(180, 194, 187),
                enlace: Color32::from_rgb(110, 231, 168),
                linea: Color32::from_rgb(42, 59, 52),
            },
            Tema::Papel => Paleta {
                fondo: Color32::from_rgb(251, 247, 238),
                barra: Color32::from_rgb(242, 235, 221),
                campo: Color32::from_rgb(255, 255, 255),
                texto: Color32::from_rgb(42, 38, 32),
                tenue: Color32::from_rgb(94, 86, 76),
                enlace: Color32::from_rgb(14, 107, 71),
                linea: Color32::from_rgb(221, 210, 190),
            },
            Tema::Sepia => Paleta {
                fondo: Color32::from_rgb(244, 232, 208),
                barra: Color32::from_rgb(234, 219, 187),
                campo: Color32::from_rgb(251, 243, 226),
                texto: Color32::from_rgb(59, 47, 30),
                tenue: Color32::from_rgb(95, 76, 49),
                enlace: Color32::from_rgb(11, 90, 85),
                linea: Color32::from_rgb(210, 191, 155),
            },
            Tema::AltoContraste => Paleta {
                fondo: Color32::from_rgb(0, 0, 0),
                barra: Color32::from_rgb(10, 10, 10),
                campo: Color32::from_rgb(0, 0, 0),
                texto: Color32::from_rgb(255, 255, 255),
                tenue: Color32::from_rgb(224, 224, 224),
                enlace: Color32::from_rgb(255, 255, 0),
                linea: Color32::from_rgb(255, 255, 255),
            },
            Tema::NocheOled => Paleta {
                fondo: Color32::from_rgb(0, 0, 0),
                barra: Color32::from_rgb(11, 14, 13),
                campo: Color32::from_rgb(5, 8, 7),
                texto: Color32::from_rgb(232, 240, 236),
                tenue: Color32::from_rgb(169, 189, 180),
                enlace: Color32::from_rgb(110, 231, 168),
                linea: Color32::from_rgb(31, 43, 38),
            },
            Tema::AzulNoche => Paleta {
                fondo: Color32::from_rgb(11, 18, 32),
                barra: Color32::from_rgb(17, 27, 46),
                campo: Color32::from_rgb(7, 13, 24),
                texto: Color32::from_rgb(221, 231, 245),
                tenue: Color32::from_rgb(163, 180, 204),
                enlace: Color32::from_rgb(124, 196, 255),
                linea: Color32::from_rgb(38, 54, 80),
            },
        }
    }
}

/// Colores de un tema.
#[derive(Clone, Copy)]
pub struct Paleta {
    pub fondo: Color32,
    pub barra: Color32,
    pub campo: Color32,
    pub texto: Color32,
    pub tenue: Color32,
    pub enlace: Color32,
    pub linea: Color32,
}

/// Aplica la paleta (y la letra monoespaciada, si toca) al contexto de egui.
pub fn aplicar_tema(ctx: &egui::Context, tema: Tema, mono: bool) {
    let p = tema.paleta();
    let mut v = if tema.es_oscuro() {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.fondo;
    v.window_fill = p.barra;
    v.window_stroke = Stroke::new(1.0, p.linea);
    v.window_corner_radius = egui::CornerRadius::same(10);
    v.extreme_bg_color = p.campo;
    v.faint_bg_color = p.barra;
    v.override_text_color = Some(p.texto);
    v.selection.bg_fill = p.enlace.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.enlace);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.linea);
    v.widgets.noninteractive.bg_fill = p.barra;
    v.widgets.noninteractive.weak_bg_fill = p.barra;
    v.widgets.inactive.fg_stroke.color = p.texto;
    v.widgets.inactive.bg_fill = p.campo;
    v.widgets.inactive.weak_bg_fill = p.campo;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.linea);
    v.widgets.hovered.fg_stroke.color = p.enlace;
    v.widgets.hovered.bg_fill = p.linea;
    v.widgets.hovered.weak_bg_fill = p.linea;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.enlace);
    v.widgets.active.fg_stroke.color = p.enlace;
    v.widgets.active.bg_fill = p.enlace.gamma_multiply(0.35);
    v.widgets.active.weak_bg_fill = p.enlace.gamma_multiply(0.35);
    v.widgets.open.fg_stroke.color = p.texto;
    v.widgets.open.bg_fill = p.barra;
    v.widgets.open.weak_bg_fill = p.barra;
    ctx.set_visuals(v);
    ctx.all_styles_mut(|style| {
        for font in style.text_styles.values_mut() {
            font.family = if mono {
                egui::FontFamily::Monospace
            } else {
                egui::FontFamily::Proportional
            };
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contraste WCAG entre dos colores.
    fn contraste(a: Color32, b: Color32) -> f32 {
        fn luminancia(c: Color32) -> f32 {
            let canal = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * canal(c.r()) + 0.7152 * canal(c.g()) + 0.0722 * canal(c.b())
        }
        let (x, y) = (luminancia(a), luminancia(b));
        let (mayor, menor) = if x > y { (x, y) } else { (y, x) };
        (mayor + 0.05) / (menor + 0.05)
    }

    #[test]
    fn todos_los_temas_cumplen_aa() {
        for tema in Tema::TODOS {
            let p = tema.paleta();
            for (nombre, color) in [("texto", p.texto), ("tenue", p.tenue), ("enlace", p.enlace)] {
                for (fondo_nombre, fondo) in
                    [("fondo", p.fondo), ("barra", p.barra), ("campo", p.campo)]
                {
                    let c = contraste(color, fondo);
                    assert!(
                        c >= 4.5,
                        "{tema:?}: {nombre} sobre {fondo_nombre} da {c:.2}:1"
                    );
                }
            }
        }
    }
}

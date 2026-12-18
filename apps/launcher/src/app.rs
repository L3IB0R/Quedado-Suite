//! Interfaz del launcher: reloj, buscador, fijadas y lista de apps.

use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Align2, FontId, Layout, RichText, Sense, Stroke, Vec2};
use nucleo::tema::{Paleta, Tema};

use crate::ajustes::Ajustes;
use crate::android::{self, App};

pub struct LauncherApp {
    ajustes: Ajustes,
    apps: Vec<App>,
    filtro: String,
    aviso: Option<(String, Instant)>,
    tema_aplicado: bool,
    menu: bool,
    /// App elegida con pulsación larga (menú de acciones).
    elegida: Option<App>,
    tenia_foco: bool,
}

impl LauncherApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let mut app = Self::desde_ajustes(Ajustes::cargar(), android::listar_apps());
        nucleo::tema::aplicar_tema(&cc.egui_ctx, app.ajustes.tema, app.ajustes.mono);
        app.tema_aplicado = true;
        app
    }

    fn desde_ajustes(ajustes: Ajustes, mut apps: Vec<App>) -> Self {
        apps.sort_by_key(|a| clave_orden(&a.nombre));
        Self {
            ajustes,
            apps,
            filtro: String::new(),
            aviso: None,
            tema_aplicado: false,
            menu: false,
            elegida: None,
            tenia_foco: false,
        }
    }

    fn paleta(&self) -> Paleta {
        self.ajustes.tema.paleta()
    }

    fn avisar(&mut self, texto: impl Into<String>) {
        self.aviso = Some((texto.into(), Instant::now()));
    }

    fn refrescar(&mut self) {
        self.apps = android::listar_apps();
        self.apps.sort_by_key(|a| clave_orden(&a.nombre));
    }

    fn abrir(&mut self, app: &App) {
        match android::abrir_app(app) {
            Ok(()) => self.filtro.clear(),
            Err(e) => self.avisar(format!("{}: {e}", app.nombre)),
        }
    }

    fn contenido(&mut self, ui: &mut egui::Ui) {
        let p = self.paleta();
        let letra = self.ajustes.letra;
        let h = nucleo::hora::ahora();

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(nucleo::hora::reloj(&h))
                        .size(letra * 2.4)
                        .color(p.texto),
                );
                ui.label(
                    RichText::new(nucleo::hora::fecha(&h))
                        .size(letra * 0.85)
                        .color(p.tenue),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Texto, no iconos: la fuente de egui no trae todos los
                // símbolos y un launcher no debería enseñar recuadros vacíos.
                if ui
                    .add(
                        egui::Button::new(RichText::new("Menú").size(letra).color(p.texto))
                            .frame(false),
                    )
                    .clicked()
                {
                    self.menu = true;
                }
            });
        });
        ui.add_space(10.0);

        if self.ajustes.busqueda {
            let campo = ui.add(
                egui::TextEdit::singleline(&mut self.filtro)
                    .hint_text("Buscar app")
                    .desired_width(f32::INFINITY)
                    .font(FontId::proportional(letra)),
            );
            if campo.gained_focus() {
                // El teclado del teléfono aparece solo al enfocar.
            }
            ui.add_space(8.0);
        }

        // Fijadas: siempre arriba y en su orden.
        let fijadas: Vec<App> = self
            .ajustes
            .favoritos
            .iter()
            .filter_map(|paq| self.apps.iter().find(|a| &a.paquete == paq).cloned())
            .collect();
        if !fijadas.is_empty() {
            ui.label(RichText::new("Fijadas").size(letra * 0.78).color(p.tenue));
            for app in fijadas {
                let resp = fila_app(ui, &app.nombre, true, letra, &p);
                if resp.clicked() {
                    self.abrir(&app);
                }
                if resp.long_touched() || resp.secondary_clicked() {
                    self.elegida = Some(app.clone());
                }
            }
            ui.add_space(10.0);
        }

        let indices = filtrar(&self.apps, &self.filtro);
        ui.label(
            RichText::new(format!("Todas ({})", indices.len()))
                .size(letra * 0.78)
                .color(p.tenue),
        );
        if indices.is_empty() {
            ui.add_space(10.0);
            ui.label(
                RichText::new("No hay apps que coincidan.")
                    .size(letra)
                    .color(p.tenue),
            );
        }
        let alto_fila = letra * 2.3;
        let mut a_abrir: Option<usize> = None;
        let mut a_elegir: Option<usize> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, alto_fila, indices.len(), |ui, rango| {
                for &i in &indices[rango] {
                    let app = &self.apps[i];
                    let fijada = self.ajustes.fijada(&app.paquete);
                    let resp = fila_app(ui, &app.nombre, fijada, letra, &p);
                    if resp.clicked() {
                        a_abrir = Some(i);
                    }
                    if resp.long_touched() || resp.secondary_clicked() {
                        a_elegir = Some(i);
                    }
                }
            });
        if let Some(i) = a_abrir {
            let app = self.apps[i].clone();
            self.abrir(&app);
        }
        if let Some(i) = a_elegir {
            self.elegida = Some(self.apps[i].clone());
        }

        if let Some((texto, cuando)) = &self.aviso {
            if cuando.elapsed() > Duration::from_secs(3) {
                self.aviso = None;
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(200));
                ui.add_space(4.0);
                ui.label(RichText::new(texto).size(letra * 0.82).color(p.enlace));
            }
        }
    }

    fn ventana_menu(&mut self, ctx: &egui::Context) {
        if !self.menu {
            return;
        }
        let mut abierto = self.menu;
        let p = self.paleta();
        let mut cambio = false;
        let mut cerrar = false;
        egui::Window::new("Ajustes")
            .open(&mut abierto)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(300.0);
                ui.label(RichText::new("Tema").size(13.0).color(p.tenue));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for t in Tema::TODOS {
                        let tp = t.paleta();
                        let seleccionado = self.ajustes.tema == t;
                        let boton =
                            egui::Button::new(RichText::new(t.nombre()).size(13.5).color(tp.texto))
                                .fill(tp.fondo)
                                .stroke(Stroke::new(
                                    if seleccionado { 2.0 } else { 1.0 },
                                    if seleccionado { tp.enlace } else { tp.linea },
                                ))
                                .min_size(Vec2::new(136.0, 30.0));
                        if ui.add(boton).clicked() && !seleccionado {
                            self.ajustes.tema = t;
                            cambio = true;
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Tamaño de letra").size(13.0).color(p.tenue));
                ui.horizontal(|ui| {
                    if ui.button("A-").clicked() {
                        self.ajustes.letra = (self.ajustes.letra - 1.0).clamp(13.0, 32.0);
                        cambio = true;
                    }
                    ui.label(
                        RichText::new(format!("{:.0} pt", self.ajustes.letra))
                            .size(15.0)
                            .color(p.texto),
                    );
                    if ui.button("A+").clicked() {
                        self.ajustes.letra = (self.ajustes.letra + 1.0).clamp(13.0, 32.0);
                        cambio = true;
                    }
                });
                if ui
                    .checkbox(&mut self.ajustes.mono, "Letra monoespaciada")
                    .changed()
                {
                    cambio = true;
                }
                if ui
                    .checkbox(&mut self.ajustes.busqueda, "Buscador de apps")
                    .changed()
                {
                    cambio = true;
                }
                ui.add_space(8.0);
                ui.separator();
                if ui.button("Actualizar lista de apps").clicked() {
                    self.refrescar();
                }
                if ui.button("Ajustes de Android").clicked() {
                    if let Err(e) = android::ajustes_sistema() {
                        self.avisar(format!("Ajustes de Android: {e}"));
                    } else {
                        cerrar = true;
                    }
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "Quedado Launcher {} · MIT · sin cuentas ni rastreo",
                        crate::VERSION
                    ))
                    .size(11.5)
                    .color(p.tenue),
                );
            });
        self.menu = abierto && !cerrar;
        if cambio {
            self.ajustes.guardar();
            self.tema_aplicado = false;
        }
    }

    fn ventana_app(&mut self, ctx: &egui::Context) {
        let Some(app) = self.elegida.clone() else {
            return;
        };
        let p = self.paleta();
        let fijada = self.ajustes.fijada(&app.paquete);
        let mut abierto = true;
        let mut accion = None;
        egui::Window::new(app.nombre.clone())
            .open(&mut abierto)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(240.0);
                if ui.button("Abrir").clicked() {
                    accion = Some(Accion::Abrir);
                }
                if ui
                    .button(if fijada {
                        "Quitar de fijadas"
                    } else {
                        "Fijar arriba"
                    })
                    .clicked()
                {
                    accion = Some(Accion::Fijar);
                }
                if ui.button("Información de la app").clicked() {
                    accion = Some(Accion::Info);
                }
                let desinstalar = egui::Button::new(RichText::new("Desinstalar").color(p.enlace));
                if ui.add(desinstalar).clicked() {
                    accion = Some(Accion::Desinstalar);
                }
                ui.add_space(4.0);
                ui.label(RichText::new(&app.paquete).size(11.5).color(p.tenue));
            });
        if !abierto {
            self.elegida = None;
            return;
        }
        match accion {
            Some(Accion::Abrir) => {
                self.elegida = None;
                self.abrir(&app);
            }
            Some(Accion::Fijar) => {
                self.ajustes.alternar_fijada(&app.paquete);
                self.ajustes.guardar();
            }
            Some(Accion::Info) => {
                self.elegida = None;
                if let Err(e) = android::info_app(&app) {
                    self.avisar(format!("Información: {e}"));
                }
            }
            Some(Accion::Desinstalar) => {
                self.elegida = None;
                if let Err(e) = android::desinstalar_app(&app) {
                    self.avisar(format!("Desinstalar: {e}"));
                }
            }
            None => {}
        }
    }
}

enum Accion {
    Abrir,
    Fijar,
    Info,
    Desinstalar,
}

impl eframe::App for LauncherApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.tema_aplicado {
            nucleo::tema::aplicar_tema(&ctx, self.ajustes.tema, self.ajustes.mono);
            self.tema_aplicado = true;
        }
        // Al volver de otra app (recuperamos el foco) refrescamos la lista:
        // así aparecen las apps recién instaladas sin receptores ni servicios.
        let foco = ctx.input(|i| i.focused);
        if foco && !self.tenia_foco {
            self.refrescar();
        }
        self.tenia_foco = foco;

        let p = self.paleta();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(p.fondo)
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ui, |ui| {
                self.contenido(ui);
            });
        self.ventana_menu(&ctx);
        self.ventana_app(&ctx);
    }
}

/// Una fila de app: texto grande, área de toque cómoda y realce al pulsar.
fn fila_app(
    ui: &mut egui::Ui,
    nombre: &str,
    fijada: bool,
    letra: f32,
    p: &Paleta,
) -> egui::Response {
    let alto = letra * 2.3;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), alto), Sense::click());
    if ui.is_rect_visible(rect) {
        let pintor = ui.painter();
        if resp.hovered() || resp.is_pointer_button_down_on() {
            pintor.rect_filled(rect, 6.0, p.barra);
        }
        pintor.text(
            rect.left_center() + Vec2::new(6.0, 0.0),
            Align2::LEFT_CENTER,
            nombre,
            FontId::proportional(letra),
            if fijada { p.enlace } else { p.texto },
        );
    }
    resp
}

/// Clave de orden y búsqueda: minúsculas y sin tildes («Ñ» y «ñ» juntas).
pub fn clave_orden(texto: &str) -> String {
    texto
        .chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            otro => otro,
        })
        .collect()
}

/// Índices de las apps que coinciden con el filtro, en el orden actual.
pub fn filtrar(apps: &[App], filtro: &str) -> Vec<usize> {
    let f = clave_orden(filtro.trim());
    apps.iter()
        .enumerate()
        .filter(|(_, a)| f.is_empty() || clave_orden(&a.nombre).contains(&f))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps() -> Vec<App> {
        vec![
            App {
                nombre: "Cámara".into(),
                paquete: "org.a".into(),
                actividad: "A".into(),
            },
            App {
                nombre: "Ajustes".into(),
                paquete: "org.b".into(),
                actividad: "B".into(),
            },
            App {
                nombre: "Notas".into(),
                paquete: "org.c".into(),
                actividad: "C".into(),
            },
        ]
    }

    #[test]
    fn clave_sin_tildes_ni_mayusculas() {
        assert_eq!(clave_orden("Cámara"), "camara");
        assert_eq!(clave_orden("ÑANDÚ"), "nandu");
    }

    #[test]
    fn filtra_por_nombre_parcial_y_sin_tildes() {
        let a = apps();
        assert_eq!(filtrar(&a, ""), vec![0, 1, 2]);
        assert_eq!(filtrar(&a, "cam"), vec![0]);
        assert_eq!(filtrar(&a, "AJUS"), vec![1]);
        assert_eq!(filtrar(&a, "ca"), vec![0]);
        assert!(filtrar(&a, "zzz").is_empty());
    }

    #[test]
    fn pinta_la_pantalla_sin_panico() {
        let ajustes = Ajustes::default();
        let mut app = LauncherApp::desde_ajustes(ajustes, apps());
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let mut salida = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::pos2(0.0, 0.0),
                        Vec2::new(360.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        app.contenido(ui);
                    });
                },
            );
            salida.textures_delta.clear();
        }
    }

    #[test]
    fn pinta_con_la_letra_mas_grande_y_filtro() {
        let ajustes = Ajustes {
            letra: 32.0,
            mono: true,
            ..Default::default()
        };
        let mut app = LauncherApp::desde_ajustes(ajustes, apps());
        app.filtro = "no".into();
        let ctx = egui::Context::default();
        let mut salida = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    Vec2::new(360.0, 740.0),
                )),
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    app.contenido(ui);
                });
            },
        );
        salida.textures_delta.clear();
    }
}

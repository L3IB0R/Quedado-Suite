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
    /// La ventana de la app está pidiendo confirmación para desinstalar.
    confirmar_desinstalar: bool,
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
            confirmar_desinstalar: false,
            // La lista ya viene cargada de `new`: el primer foco no es una
            // vuelta de otra app, así que no hace falta volver a listar.
            tenia_foco: true,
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

        // Fijadas y lista comparten un solo scroll: con muchas fijadas, la
        // lista de «Todas» quedaba sin espacio y se salía del panel.
        let indices = filtrar(&self.apps, &self.filtro);
        let filas = filas(&self.apps, &indices, &self.ajustes.favoritos);
        let alto_fila = letra * 2.3;
        let mut a_abrir: Option<usize> = None;
        let mut a_elegir: Option<usize> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, alto_fila, filas.len(), |ui, rango| {
                for fila in &filas[rango] {
                    match *fila {
                        Fila::Encabezado(FilaEncabezado::Fijadas) => {
                            fila_encabezado(ui, "Fijadas", letra, &p);
                        }
                        Fila::Encabezado(FilaEncabezado::Todas { total }) => {
                            fila_encabezado(ui, &format!("Todas ({total})"), letra, &p);
                        }
                        Fila::Vacio => {
                            let texto = if self.filtro.trim().is_empty() {
                                "No se encontraron apps instaladas."
                            } else {
                                "No hay apps que coincidan."
                            };
                            fila_encabezado(ui, texto, letra, &p);
                        }
                        Fila::App(i) => {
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
                    }
                }
            });
        if let Some(i) = a_abrir {
            let app = self.apps[i].clone();
            self.abrir(&app);
        }
        if let Some(i) = a_elegir {
            self.elegida = Some(self.apps[i].clone());
            self.confirmar_desinstalar = false;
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
                if ui
                    .checkbox(
                        &mut self.ajustes.mostrar_desinstalar,
                        "Permitir desinstalar desde el menú",
                    )
                    .changed()
                {
                    cambio = true;
                }
                ui.label(
                    RichText::new("Pide confirmación aquí y en el sistema.")
                        .size(11.5)
                        .color(p.tenue),
                );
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
            self.confirmar_desinstalar = false;
            return;
        };
        let p = self.paleta();
        let fijada = self.ajustes.fijada(&app.paquete);
        let confirmando = self.confirmar_desinstalar;
        let mostrar_desinstalar = self.ajustes.mostrar_desinstalar;
        let mut abierto = true;
        let mut accion = None;
        egui::Window::new(app.nombre.clone())
            .open(&mut abierto)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(240.0);
                if confirmando {
                    // Segunda puerta, dentro de la app: el diálogo del
                    // sistema que viene después es la tercera.
                    ui.label(
                        RichText::new(format!("¿Desinstalar «{}»?", app.nombre))
                            .size(16.0)
                            .color(p.texto),
                    );
                    ui.add_space(4.0);
                    let si = egui::Button::new(RichText::new("Sí, desinstalar").color(p.enlace));
                    if ui.add(si).clicked() {
                        accion = Some(Accion::ConfirmarDesinstalar);
                    }
                    if ui.button("Cancelar").clicked() {
                        accion = Some(Accion::CancelarDesinstalar);
                    }
                } else {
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
                    // Oculto salvo que se permita en Menú: un roce no debe
                    // ofrecer la puerta de desinstalar.
                    if mostrar_desinstalar {
                        ui.add_space(6.0);
                        let desinstalar =
                            egui::Button::new(RichText::new("Desinstalar").color(p.enlace));
                        if ui.add(desinstalar).clicked() {
                            accion = Some(Accion::PedirDesinstalar);
                        }
                    }
                }
                ui.add_space(4.0);
                ui.label(RichText::new(&app.paquete).size(11.5).color(p.tenue));
            });
        if !abierto {
            self.cerrar_ventana();
            return;
        }
        if let Some(accion) = accion {
            self.ejecutar_accion(&app, accion);
        }
    }

    fn cerrar_ventana(&mut self) {
        self.elegida = None;
        self.confirmar_desinstalar = false;
    }

    /// Aplica la acción elegida en la ventana de una app. Separado de la
    /// interfaz para poder probar las transiciones sin teléfono.
    fn ejecutar_accion(&mut self, app: &App, accion: Accion) {
        match accion {
            Accion::Abrir => {
                self.cerrar_ventana();
                self.abrir(app);
            }
            Accion::Fijar => {
                self.ajustes.alternar_fijada(&app.paquete);
                self.ajustes.guardar();
            }
            Accion::Info => {
                self.cerrar_ventana();
                if let Err(e) = android::info_app(app) {
                    self.avisar(format!("Información: {e}"));
                }
            }
            Accion::PedirDesinstalar => {
                // Sin el permiso en Menú no se entra en confirmación.
                if self.ajustes.mostrar_desinstalar {
                    self.confirmar_desinstalar = true;
                }
            }
            Accion::CancelarDesinstalar => {
                self.confirmar_desinstalar = false;
            }
            Accion::ConfirmarDesinstalar => {
                // Único camino que llama al sistema: exige el ajuste activo
                // y la confirmación propia (que se limpia al cerrar).
                if self.confirmar_desinstalar && self.ajustes.mostrar_desinstalar {
                    self.cerrar_ventana();
                    if let Err(e) = android::desinstalar_app(app) {
                        self.avisar(format!("Desinstalar: {e}"));
                    }
                }
            }
        }
    }

    /// Paneles, lista y ventanas de un fotograma.
    ///
    /// Va aparte de `eframe::App::ui` para poder probarlo sin un `Frame`.
    fn marco(&mut self, ui: &mut egui::Ui) {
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
        // El aviso vive en su propia barra inferior. Dentro del scroll quedaba
        // debajo del borde y los fallos pasaban en silencio.
        if let Some((texto, cuando)) = self.aviso.clone() {
            if cuando.elapsed() > Duration::from_secs(4) {
                self.aviso = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
                let letra = self.ajustes.letra;
                egui::Panel::bottom("aviso")
                    .frame(
                        egui::Frame::NONE
                            .fill(p.barra)
                            .inner_margin(egui::Margin::symmetric(14, 10)),
                    )
                    .show(ui, |ui| {
                        ui.label(RichText::new(texto).size(letra * 0.82).color(p.enlace));
                    });
            }
        }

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

enum Accion {
    Abrir,
    Fijar,
    Info,
    PedirDesinstalar,
    CancelarDesinstalar,
    ConfirmarDesinstalar,
}

impl eframe::App for LauncherApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.marco(ui);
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

/// Una fila del listado: un encabezado de sección, una app o el aviso de
/// lista vacía.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fila {
    Encabezado(FilaEncabezado),
    /// Índice dentro de la lista de apps.
    App(usize),
    /// No quedó ninguna app que pintar.
    Vacio,
}

/// Encabezados de sección de la lista.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilaEncabezado {
    Fijadas,
    Todas { total: usize },
}

/// Filas que se pintan: las fijadas primero, en el orden guardado, y después
/// todas las que pasan el filtro. Una sola lista para un solo scroll.
pub fn filas(apps: &[App], indices: &[usize], favoritos: &[String]) -> Vec<Fila> {
    let mut fijadas: Vec<usize> = Vec::new();
    for paquete in favoritos {
        if let Some(i) = apps.iter().position(|a| &a.paquete == paquete)
            && !fijadas.contains(&i)
        {
            fijadas.push(i);
        }
    }
    let mut filas = Vec::with_capacity(fijadas.len() + indices.len() + 2);
    if !fijadas.is_empty() {
        filas.push(Fila::Encabezado(FilaEncabezado::Fijadas));
        filas.extend(fijadas.into_iter().map(Fila::App));
    }
    filas.push(Fila::Encabezado(FilaEncabezado::Todas {
        total: indices.len(),
    }));
    if indices.is_empty() {
        filas.push(Fila::Vacio);
    } else {
        filas.extend(indices.iter().copied().map(Fila::App));
    }
    filas
}

/// Una fila de encabezado, de la misma altura que las de apps para que
/// `show_rows` mida bien las visibles.
fn fila_encabezado(ui: &mut egui::Ui, texto: &str, letra: f32, p: &Paleta) {
    let alto = letra * 2.3;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), alto), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().text(
            rect.left_center() + Vec2::new(6.0, 0.0),
            Align2::LEFT_CENTER,
            texto,
            FontId::proportional(letra * 0.78),
            p.tenue,
        );
    }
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

    fn entrada(w: f32, h: f32) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                Vec2::new(w, h),
            )),
            ..Default::default()
        }
    }

    /// Pinta dos fotogramas con el mismo contexto (las ventanas de egui
    /// terminan de colocarse en el segundo) y devuelve el último.
    fn pintar(app: &mut LauncherApp, w: f32, h: f32) -> egui::FullOutput {
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let mut salida = ctx.run_ui(entrada(w, h), |ui| app.marco(ui));
            salida.textures_delta.clear();
        }
        let mut salida = ctx.run_ui(entrada(w, h), |ui| app.marco(ui));
        salida.textures_delta.clear();
        salida
    }

    #[test]
    fn fijadas_van_primero_y_en_su_orden() {
        let a = apps();
        let indices = filtrar(&a, "");
        let favoritos = vec!["org.b".to_string(), "org.a".to_string()];
        let f = filas(&a, &indices, &favoritos);
        assert_eq!(
            f,
            vec![
                Fila::Encabezado(FilaEncabezado::Fijadas),
                Fila::App(1),
                Fila::App(0),
                Fila::Encabezado(FilaEncabezado::Todas { total: 3 }),
                Fila::App(0),
                Fila::App(1),
                Fila::App(2),
            ]
        );
    }

    #[test]
    fn fijadas_inexistentes_o_repetidas_se_ignoran() {
        let a = apps();
        let indices = filtrar(&a, "");
        let f = filas(
            &a,
            &indices,
            &["org.noexiste".into(), "org.c".into(), "org.c".into()],
        );
        assert_eq!(f[0], Fila::Encabezado(FilaEncabezado::Fijadas));
        assert_eq!(f[1], Fila::App(2));
        assert_eq!(f[2], Fila::Encabezado(FilaEncabezado::Todas { total: 3 }));
        // Sin fijadas válidas no hay encabezado «Fijadas».
        let sin = filas(&a, &indices, &["org.noexiste".into()]);
        assert_eq!(sin[0], Fila::Encabezado(FilaEncabezado::Todas { total: 3 }));
    }

    #[test]
    fn muchas_fijadas_no_quedan_fuera_de_la_lista() {
        let mut a = apps();
        for i in 0..12 {
            a.push(App {
                nombre: format!("App {i:02}"),
                paquete: format!("org.x{i}"),
                actividad: "X".into(),
            });
        }
        let favoritos: Vec<String> = a.iter().map(|x| x.paquete.clone()).collect();
        let indices: Vec<usize> = (0..a.len()).collect();
        let f = filas(&a, &indices, &favoritos);
        // 1 encabezado + 15 fijadas + 1 encabezado + 15 apps.
        assert_eq!(f.len(), 32);
        assert_eq!(f[0], Fila::Encabezado(FilaEncabezado::Fijadas));
        assert_eq!(f[16], Fila::Encabezado(FilaEncabezado::Todas { total: 15 }));
        assert_eq!(f[31], Fila::App(14));
        // Y se pinta sin pánico a la letra más grande.
        let mut app = LauncherApp::desde_ajustes(
            Ajustes {
                letra: 32.0,
                favoritos,
                ..Default::default()
            },
            a,
        );
        pintar(&mut app, 360.0, 760.0);
    }

    #[test]
    fn filtro_no_esconde_las_fijadas_y_vacio_se_avisa() {
        let a = apps();
        let indices = filtrar(&a, "cam");
        let f = filas(&a, &indices, &["org.b".into()]);
        assert_eq!(
            f,
            vec![
                Fila::Encabezado(FilaEncabezado::Fijadas),
                Fila::App(1),
                Fila::Encabezado(FilaEncabezado::Todas { total: 1 }),
                Fila::App(0),
            ]
        );
        let vacio = filas(&a, &filtrar(&a, "zzz"), &[]);
        assert_eq!(
            vacio,
            vec![
                Fila::Encabezado(FilaEncabezado::Todas { total: 0 }),
                Fila::Vacio,
            ]
        );
    }

    #[test]
    fn pinta_la_pantalla_sin_panico() {
        let mut app = LauncherApp::desde_ajustes(Ajustes::default(), apps());
        for _ in 0..2 {
            pintar(&mut app, 360.0, 760.0);
        }
    }

    #[test]
    fn pinta_con_la_letra_mas_grande_y_filtro() {
        let mut app = LauncherApp::desde_ajustes(
            Ajustes {
                letra: 32.0,
                mono: true,
                ..Default::default()
            },
            apps(),
        );
        app.filtro = "no".into();
        pintar(&mut app, 360.0, 740.0);
        app.filtro = "zzz".into();
        pintar(&mut app, 360.0, 740.0);
    }

    #[test]
    fn el_aviso_se_ve_dentro_de_la_pantalla() {
        let mut app = LauncherApp::desde_ajustes(Ajustes::default(), apps());
        app.avisar("No pude abrir Cámara: prueba");
        let alto = 760.0;
        let salida = pintar(&mut app, 360.0, alto);
        let mut visto = false;
        for cs in &salida.shapes {
            if let egui::epaint::Shape::Text(t) = &cs.shape
                && t.galley.text().contains("No pude abrir")
            {
                visto = true;
                let caja = egui::Rect::from_min_size(t.pos, t.galley.size());
                assert!(caja.max.y <= alto, "el aviso se sale por abajo: {caja:?}");
                assert!(caja.min.y >= 0.0, "el aviso se sale por arriba: {caja:?}");
                assert!(
                    cs.clip_rect.contains_rect(caja),
                    "el aviso queda recortado: {caja:?} fuera de {:?}",
                    cs.clip_rect
                );
            }
        }
        assert!(visto, "no se pintó el aviso");
    }

    #[test]
    fn el_aviso_caduca_solo() {
        let mut app = LauncherApp::desde_ajustes(Ajustes::default(), apps());
        app.aviso = Some((
            "Error viejo".into(),
            Instant::now() - Duration::from_secs(5),
        ));
        pintar(&mut app, 360.0, 760.0);
        assert!(app.aviso.is_none(), "el aviso caducado debería desaparecer");
    }

    fn hay_texto(salida: &egui::FullOutput, buscado: &str) -> bool {
        salida.shapes.iter().any(|cs| {
            matches!(&cs.shape, egui::epaint::Shape::Text(t) if t.galley.text().contains(buscado))
        })
    }

    #[test]
    fn desinstalar_solo_se_dibuja_si_se_permite_en_ajustes() {
        let a = apps();
        let mut app = LauncherApp::desde_ajustes(Ajustes::default(), a.clone());
        app.elegida = Some(a[0].clone());
        let salida = pintar(&mut app, 360.0, 760.0);
        assert!(hay_texto(&salida, "Abrir"));
        assert!(hay_texto(&salida, "Información de la app"));
        assert!(
            !hay_texto(&salida, "Desinstalar"),
            "con el ajuste apagado no debe ofrecerse Desinstalar"
        );

        app.ajustes.mostrar_desinstalar = true;
        let salida = pintar(&mut app, 360.0, 760.0);
        assert!(hay_texto(&salida, "Desinstalar"));
        assert!(
            !hay_texto(&salida, "¿Desinstalar"),
            "aún no pide confirmación"
        );
    }

    #[test]
    fn la_confirmacion_solo_muestra_si_y_cancelar() {
        let a = apps();
        let mut app = LauncherApp::desde_ajustes(
            Ajustes {
                mostrar_desinstalar: true,
                ..Default::default()
            },
            a.clone(),
        );
        app.elegida = Some(a[0].clone());
        app.ejecutar_accion(&a[0], Accion::PedirDesinstalar);
        assert!(app.confirmar_desinstalar);
        assert!(app.elegida.is_some(), "pedir no cierra la ventana");
        assert!(app.aviso.is_none(), "pedir no llama al sistema");

        let salida = pintar(&mut app, 360.0, 760.0);
        assert!(hay_texto(&salida, "¿Desinstalar «Cámara»?"));
        assert!(hay_texto(&salida, "Sí, desinstalar"));
        assert!(hay_texto(&salida, "Cancelar"));
        assert!(!hay_texto(&salida, "Abrir"));
        assert!(!hay_texto(&salida, "Información de la app"));
        assert!(!hay_texto(&salida, "Fijar arriba"));
    }

    #[test]
    fn transiciones_de_desinstalar() {
        let camera = apps()[0].clone();

        // Con el ajuste apagado, ni pedir ni forzar confirmar hacen nada.
        let mut app = LauncherApp::desde_ajustes(Ajustes::default(), apps());
        app.elegida = Some(camera.clone());
        app.ejecutar_accion(&camera, Accion::PedirDesinstalar);
        assert!(!app.confirmar_desinstalar);
        assert!(app.elegida.is_some());
        app.ejecutar_accion(&camera, Accion::ConfirmarDesinstalar);
        assert!(app.elegida.is_some());
        assert!(app.aviso.is_none());

        // Con el ajuste encendido: pedir abre la confirmación sin cerrar.
        app.ajustes.mostrar_desinstalar = true;
        app.ejecutar_accion(&camera, Accion::PedirDesinstalar);
        assert!(app.confirmar_desinstalar);
        assert!(app.elegida.is_some());
        assert!(app.aviso.is_none());

        // Cancelar vuelve al menú normal, sin cerrar.
        app.ejecutar_accion(&camera, Accion::CancelarDesinstalar);
        assert!(!app.confirmar_desinstalar);
        assert!(app.elegida.is_some());

        // Confirmar sin haber pedido confirmación no hace nada.
        app.ejecutar_accion(&camera, Accion::ConfirmarDesinstalar);
        assert!(app.elegida.is_some());
        assert!(app.aviso.is_none());

        // Pedir y confirmar: cierra la ventana y llama a Android.
        // En escritorio esa llamada falla y deja el aviso, que es la prueba
        // de que el único camino que dispara la desinstalación es este.
        app.ejecutar_accion(&camera, Accion::PedirDesinstalar);
        app.ejecutar_accion(&camera, Accion::ConfirmarDesinstalar);
        assert!(!app.confirmar_desinstalar);
        assert!(app.elegida.is_none());
        let (texto, _) = app
            .aviso
            .clone()
            .expect("en escritorio debe avisar del fallo");
        assert!(texto.starts_with("Desinstalar:"), "{texto}");
    }

    #[test]
    fn cerrar_la_ventana_cancela_la_confirmacion() {
        let mut app = LauncherApp::desde_ajustes(
            Ajustes {
                mostrar_desinstalar: true,
                ..Default::default()
            },
            apps(),
        );
        app.elegida = Some(apps()[1].clone());
        app.confirmar_desinstalar = true;
        app.cerrar_ventana();
        assert!(!app.confirmar_desinstalar);
        assert!(app.elegida.is_none());

        // Y volver a abrir el menú de otra app tampoco arrastra la confirmación.
        app.elegida = Some(apps()[0].clone());
        assert!(!app.confirmar_desinstalar);
    }
}

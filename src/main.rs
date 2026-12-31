#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Azogue: galería local de recursos visuales (imágenes, vídeos y otros archivos) con miniaturas en caché,
//! filtros, favoritos y etiquetas, y conversión por lotes de lo seleccionado. Fluida con miles de archivos:
//! solo se pintan y se generan las visibles.

mod convertir;
mod gotas;
mod logica;

use comun::{Aviso, Idioma, Marca, Paleta, eframe, egui, ic};
use egui::{Align, Color32, CornerRadius, FontFamily, FontId, Layout, Rect, RichText, Sense, Stroke, TextureHandle, pos2, vec2};
use convertir::{Formato, Opciones, Tam};
use logica::{Entrada, Filtro, Orden, Tipo};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};

// `id` sigue siendo "vitrina": es la carpeta de los datos de quien ya usaba la app.
const MARCA: Marca = Marca { nombre: "Azogue", id: "vitrina", acento_claro: "#a84300", acento_oscuro: "#ff7a1a", icono_png: include_bytes!("../assets/icon.png") };
const ICO_CORAZON: char = '\u{E2A8}';
const ICO_PELICULA: char = '\u{E792}';
const ICO_ARCHIVO_VACIO: char = '\u{E704}';
const ICO_ABRIR: char = '\u{E5DE}';
const ICO_CARPETA_ABIERTA: char = '\u{E256}';
const ICO_ATRAS: char = '\u{E058}';
const ICO_IZQ: char = '\u{E138}';
const ICO_DER: char = '\u{E13A}';

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Datos {
    idioma: Option<Idioma>,
    carpetas: Vec<PathBuf>,
    favoritos: BTreeSet<String>,
    etiquetas: BTreeMap<String, Vec<String>>,
    lado: f32,
    orden: Orden,
    conversion: Conversion,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct Conversion {
    formato: Formato,
    calidad: u8,
    tam: Tam,
    /// None = junto al original.
    carpeta: Option<PathBuf>,
    auto: bool,
}

impl Default for Conversion {
    fn default() -> Self {
        Self { formato: Formato::Jpg, calidad: 95, tam: Tam::Original, carpeta: None, auto: false }
    }
}

enum Paso {
    Uno(PathBuf, Result<(PathBuf, u64), String>),
    Fin,
}

impl Default for Datos {
    fn default() -> Self {
        Self { idioma: None, carpetas: vec![], favoritos: BTreeSet::new(), etiquetas: BTreeMap::new(), lado: 170.0, orden: Orden::Reciente, conversion: Conversion::default() }
    }
}

struct Peticion {
    ruta: PathBuf,
    clave: u64,
}

type Cola = Arc<(Mutex<Vec<Peticion>>, Condvar)>;

struct Detalle {
    clave: u64,
    img: Result<(egui::ColorImage, (u32, u32)), String>,
}

struct App {
    datos: Datos,
    idioma: Idioma,
    sucio: bool,
    todas: Vec<Entrada>,
    filtrado: Vec<usize>,
    filtro: Filtro,
    refiltrar: bool,
    conteos: [usize; 3],
    etiquetas_cont: Vec<(String, usize)>,
    escaneo: Option<(Receiver<Vec<Entrada>>, Arc<AtomicBool>)>,
    cola: Cola,
    rx_mini: Receiver<(u64, Option<egui::ColorImage>)>,
    texturas: HashMap<u64, Option<TextureHandle>>,
    visibles: HashSet<u64>,
    cola_ultima: Vec<u64>,
    detalle: Option<usize>,
    det_tex: Option<(u64, TextureHandle, (u32, u32))>,
    det_pide: Option<u64>,
    det_error: Option<(u64, String)>,
    rx_det: Option<Receiver<Detalle>>,
    nueva_etiqueta: String,
    aviso: Aviso,
    id_buscar: egui::Id,
    // conversión por lotes
    seleccion: BTreeSet<PathBuf>,
    rx_lote: Option<Receiver<Paso>>,
    cancelar: Arc<AtomicBool>,
    total: usize,
    /// Convertidas en el lote en marcha o en el último: original → (salida, bytes).
    hechas: BTreeMap<PathBuf, (PathBuf, u64)>,
    errores: BTreeMap<PathBuf, String>,
    ultima_salida: Option<PathBuf>,
    // marca: logotipo, signo e iconos (máscaras que se tiñen con el color del tema)
    arte: HashMap<&'static str, TextureHandle>,
    /// Proporción ancho/alto de cada imagen, para la mampostería.
    razones: HashMap<u64, f32>,
    pide_razones: Sender<Vec<(u64, PathBuf)>>,
    rx_razones: Receiver<Vec<(u64, f32)>>,
    medidas: HashMap<u64, Option<(u32, u32)>>,
    /// Última imagen marcada o vista: la que describe el panel de detalles.
    foco: Option<usize>,
    opciones: bool,
    /// Gotas que caen desde una miniatura elegida hasta la barra: origen y momento.
    caidas: Vec<(egui::Pos2, f64)>,
    /// Frase y momento (reloj de egui) del último lote terminado.
    fin: Option<(f64, String)>,
}

fn arte(ctx: &egui::Context) -> HashMap<&'static str, TextureHandle> {
    let lista: [(&'static str, &[u8]); 8] = [
        ("nombre", include_bytes!("../assets/nombre.png")),
        ("signo", include_bytes!("../assets/signo.png")),
        ("galeria", include_bytes!("../assets/ico-galeria.png")),
        ("juntar", include_bytes!("../assets/ico-juntar.png")),
        ("convertir", include_bytes!("../assets/ico-convertir.png")),
        ("favorita", include_bytes!("../assets/ico-favorita.png")),
        ("etiqueta", include_bytes!("../assets/ico-etiqueta.png")),
        ("intacto", include_bytes!("../assets/ico-intacto.png")),
    ];
    lista
        .into_iter()
        .filter_map(|(n, b)| {
            let img = image::load_from_memory(b).ok()?.into_rgba8();
            let c = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            Some((n, ctx.load_texture(n, c, egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear)))))
        })
        .collect()
}

/// Las fotos por medir van; vuelve la proporción de cada una.
type Medidor = (Sender<Vec<(u64, PathBuf)>>, Receiver<Vec<(u64, f32)>>);

/// Lee solo las cabeceras, en su propio hilo, para que la cuadrícula conozca las proporciones.
fn medidor(ctx: egui::Context) -> Medidor {
    let (tx, rx) = channel::<Vec<(u64, PathBuf)>>();
    let (tx2, rx2) = channel();
    std::thread::spawn(move || {
        for lote in rx {
            let v = lote.into_iter().filter_map(|(c, r)| image::image_dimensions(r).ok().map(|(w, h)| (c, w as f32 / h.max(1) as f32))).collect();
            if tx2.send(v).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    });
    (tx, rx2)
}

fn color_muestra(clave: u64) -> egui::ColorImage {
    let (w, h) = ([160usize, 90, 210, 120, 150][clave as usize % 5], 120usize);
    let tono = (clave % 360) as f32;
    let hsv = |h: f32, s: f32, v: f32| -> Color32 {
        let c = egui::ecolor::Hsva::new(h / 360.0, s, v, 1.0);
        Color32::from(c)
    };
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let t = (x as f32 / w as f32 + y as f32 / h as f32) / 2.0;
            px.push(hsv((tono + 60.0 * t) % 360.0, 0.55, 0.55 + 0.4 * (1.0 - t)));
        }
    }
    egui::ColorImage { size: [w, h], pixels: px, source_size: vec2(w as f32, h as f32) }
}

fn ejemplo() -> (Vec<Entrada>, BTreeSet<String>, BTreeMap<String, Vec<String>>) {
    let nombres = [
        ("hero-banner.png", Tipo::Imagen), ("moodboard-autumn.jpg", Tipo::Imagen), ("logo-pack.png", Tipo::Imagen), ("product-shot-01.webp", Tipo::Imagen),
        ("fluid-sim-render.mp4", Tipo::Video), ("icons-sheet.png", Tipo::Imagen), ("city-street.jpg", Tipo::Imagen), ("texture-concrete.jpg", Tipo::Imagen),
        ("color-palette.png", Tipo::Imagen), ("promo-cut.mov", Tipo::Video), ("brand-guidelines.pdf", Tipo::Otro), ("poster-mockup.jpg", Tipo::Imagen),
        ("studio-lights.jpg", Tipo::Imagen), ("typography-study.png", Tipo::Imagen), ("phone-mockup.png", Tipo::Imagen), ("intro-animation.mkv", Tipo::Video),
        ("landscape-dusk.jpg", Tipo::Imagen), ("a-very-long-file-name-for-a-visual-resource-that-needs-cutting.png", Tipo::Imagen), ("source.psd", Tipo::Otro), ("pattern-dots.png", Tipo::Imagen),
    ];
    let mut v = vec![];
    for r in 0..3 {
        for (n, t) in nombres {
            let nombre = if r == 0 { n.to_string() } else { format!("{r}-{n}") };
            let ruta = PathBuf::from(format!(r"C:\Assets\Visual\{nombre}"));
            let fecha = 1_764_000_000 - (v.len() as u64) * 86_400;
            let bytes = 400_000 + (v.len() as u64) * 137_000;
            v.push(Entrada { busca: nombre.to_lowercase(), clave: logica::clave_de(&ruta, fecha, bytes), nombre, tipo: t, bytes, fecha, ruta });
        }
    }
    let fav = [0usize, 3, 6, 9, 16].iter().map(|&i| logica::clave_ruta(&v[i].ruta)).collect();
    let mut et = BTreeMap::new();
    for (i, t) in [(0usize, "branding"), (2, "branding"), (3, "product"), (6, "city"), (7, "texture"), (11, "print")] {
        et.insert(logica::clave_ruta(&v[i].ruta), vec![t.to_string()]);
    }
    (v, fav, et)
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let captura = comun::captura_activa();
        let datos: Datos = if captura { Datos::default() } else { comun::cargar(MARCA.id, "datos.json") };
        let idioma = datos.idioma.unwrap_or_else(comun::idioma_inicial);
        let cache = comun::ruta_datos(MARCA.id, "miniaturas");
        let cola: Cola = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
        let (tx, rx_mini) = channel();
        if !captura {
            for _ in 0..3 {
                let (cola, tx, cache, ctx) = (cola.clone(), tx.clone(), cache.clone(), cc.egui_ctx.clone());
                std::thread::spawn(move || trabajador(cola, tx, cache, ctx));
            }
        }
        let mut filtro = Filtro { orden: datos.orden, ..Default::default() };
        let (pide_razones, rx_razones) = medidor(cc.egui_ctx.clone());
        let mut app = Self {
            datos,
            idioma,
            sucio: false,
            todas: vec![],
            filtrado: vec![],
            filtro: filtro.clone(),
            refiltrar: true,
            conteos: [0; 3],
            etiquetas_cont: vec![],
            escaneo: None,
            cola,
            rx_mini,
            texturas: HashMap::new(),
            visibles: HashSet::new(),
            cola_ultima: vec![],
            detalle: None,
            det_tex: None,
            det_pide: None,
            det_error: None,
            rx_det: None,
            nueva_etiqueta: String::new(),
            aviso: Aviso::default(),
            id_buscar: egui::Id::unique("vitrina-buscar"),
            seleccion: BTreeSet::new(),
            rx_lote: None,
            cancelar: Arc::new(AtomicBool::new(false)),
            total: 0,
            hechas: BTreeMap::new(),
            errores: BTreeMap::new(),
            ultima_salida: None,
            arte: arte(&cc.egui_ctx),
            razones: HashMap::new(),
            pide_razones,
            rx_razones,
            medidas: HashMap::new(),
            foco: None,
            opciones: false,
            caidas: vec![],
            fin: None,
        };
        if captura {
            let vista = comun::vista_captura().unwrap_or_default();
            if vista != "vacio" {
                let (mut v, fav, et) = ejemplo();
                let mut carpetas = vec![PathBuf::from(r"C:\Assets\Visual"), PathBuf::from(r"D:\Inspiration")];
                // COMUN_FOTOS=<carpeta>: capturas con fotos de verdad en vez de degradados.
                if let Some(f) = std::env::var_os("COMUN_FOTOS").map(PathBuf::from) {
                    v.clear();
                    logica::escanear(std::slice::from_ref(&f), |l| {
                        v.extend(l);
                        true
                    });
                    carpetas = vec![f];
                }
                for e in &v {
                    if e.tipo == Tipo::Imagen {
                        let img = logica::abrir(&e.ruta).map(|i| {
                            let t = i.thumbnail(logica::LADO_MINIATURA, logica::LADO_MINIATURA).to_rgba8();
                            egui::ColorImage::from_rgba_unmultiplied([t.width() as usize, t.height() as usize], t.as_raw())
                        });
                        app.texturas.insert(e.clave, Some(cc.egui_ctx.load_texture(format!("m{}", e.clave), img.unwrap_or_else(|_| color_muestra(e.clave)), egui::TextureOptions::LINEAR)));
                    }
                }
                app.datos.carpetas = carpetas;
                app.datos.favoritos = fav;
                app.datos.etiquetas = et;
                app.todas = v;
                if vista == "filtro" {
                    filtro.tipo = Some(Tipo::Imagen);
                    filtro.texto = "mock".into();
                    app.filtro = filtro;
                }
                if vista == "detalle" && std::env::var_os("COMUN_FOTOS").is_some() {
                    app.detalle = Some(0); // se carga la imagen de verdad
                } else if vista == "detalle" {
                    app.detalle = Some(0);
                    let c = app.todas[0].clave;
                    app.det_tex = Some((c, cc.egui_ctx.load_texture("det", color_muestra(c), egui::TextureOptions::LINEAR), (3200, 2400)));
                    app.det_pide = Some(c);
                }
                if vista == "seleccion" || vista == "lote" || vista == "opciones" {
                    app.opciones = vista == "opciones";
                    app.seleccion = app.todas.iter().filter(|e| e.tipo == Tipo::Imagen).skip(1).step_by(2).take(6).map(|e| e.ruta.clone()).collect();
                    app.datos.conversion.formato = Formato::Webp;
                }
                if vista == "lote" {
                    let mut s = app.seleccion.iter().cloned();
                    app.total = 6;
                    app.errores = s.next().map(|r| (r, "The image could not be decoded".to_string())).into_iter().collect();
                    app.hechas = s.take(3).map(|r| (r, (PathBuf::from("x.webp"), 210_000))).collect();
                    let (tx, rx) = channel();
                    std::mem::forget(tx); // simula un lote en marcha que no termina
                    app.rx_lote = Some(rx);
                }
                app.recalcular();
            }
        } else if !app.datos.carpetas.is_empty() {
            app.escanear(&cc.egui_ctx);
        }
        app
    }

    fn t<'a>(&self, en: &'a str, es: &'a str) -> &'a str {
        self.idioma.t(en, es)
    }

    fn guardar(&mut self) {
        self.datos.idioma = Some(self.idioma);
        self.datos.orden = self.filtro.orden;
        if let Err(e) = comun::guardar(MARCA.id, "datos.json", &self.datos) {
            self.aviso.error(format!("{}: {e}", self.t("Could not save your data", "No se pudieron guardar tus datos")));
        }
        self.sucio = false;
    }

    fn recalcular(&mut self) {
        self.filtrado = logica::filtrar(&self.todas, &self.filtro, &self.datos.favoritos, &self.datos.etiquetas);
        self.conteos = [Tipo::Imagen, Tipo::Video, Tipo::Otro].map(|t| self.todas.iter().filter(|e| e.tipo == t).count());
        self.etiquetas_cont = logica::contar_etiquetas(&self.datos.etiquetas);
        self.refiltrar = false;
    }

    fn escanear(&mut self, ctx: &egui::Context) {
        if let Some((_, stop)) = &self.escaneo {
            stop.store(true, Ordering::SeqCst);
        }
        self.todas.clear();
        self.texturas.clear();
        self.foco = None;
        self.detalle = None;
        self.refiltrar = true;
        if self.datos.carpetas.is_empty() {
            self.escaneo = None;
            self.seleccion.clear();
            return;
        }
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.escaneo = Some((rx, stop.clone()));
        let (carpetas, ctx) = (self.datos.carpetas.clone(), ctx.clone());
        std::thread::spawn(move || {
            logica::escanear(&carpetas, |lote| {
                let ok = !stop.load(Ordering::SeqCst) && tx.send(lote).is_ok();
                ctx.request_repaint();
                ok
            });
            ctx.request_repaint();
        });
    }

    fn agregar_carpeta(&mut self, ctx: &egui::Context, d: PathBuf) {
        if !d.is_dir() {
            return;
        }
        if self.datos.carpetas.iter().any(|c| d.starts_with(c)) {
            self.aviso.error(self.t("That folder is already in your library.", "Esa carpeta ya está en tu biblioteca."));
            return;
        }
        self.datos.carpetas.retain(|c| !c.starts_with(&d)); // la nueva abarca a las que contenía
        self.datos.carpetas.push(d);
        self.sucio = true;
        self.escanear(ctx);
    }

    fn pedir_carpeta(&mut self, ctx: &egui::Context) {
        if let Some(d) = rfd::FileDialog::new().pick_folder() {
            self.agregar_carpeta(ctx, d);
        }
    }

    fn sondear(&mut self, ctx: &egui::Context) {
        let mut fin = false;
        if let Some((rx, _)) = &self.escaneo {
            loop {
                match rx.try_recv() {
                    Ok(l) => {
                        let _ = self.pide_razones.send(l.iter().filter(|e| logica::decodificable(&e.ruta)).map(|e| (e.clave, e.ruta.clone())).collect());
                        self.todas.extend(l);
                        self.refiltrar = true;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(_) => {
                        fin = true;
                        break;
                    }
                }
            }
        }
        if fin {
            self.escaneo = None;
            self.refiltrar = true;
            let hay: HashSet<&PathBuf> = self.todas.iter().map(|e| &e.ruta).collect();
            self.seleccion.retain(|r| hay.contains(r));
        }
        self.sondear_lote(ctx);
        while let Ok(v) = self.rx_razones.try_recv() {
            self.razones.extend(v);
        }
        while let Ok((clave, img)) = self.rx_mini.try_recv() {
            // la miniatura ya viene girada según EXIF: manda su proporción
            if let Some(c) = &img {
                self.razones.insert(clave, c.size[0] as f32 / c.size[1].max(1) as f32);
            }
            let tex = img.map(|c| ctx.load_texture(format!("m{clave}"), c, egui::TextureOptions::LINEAR));
            self.texturas.insert(clave, tex);
        }
        if self.texturas.len() > 700 {
            let v = &self.visibles;
            self.texturas.retain(|k, _| v.contains(k));
        }
        if let Some(rx) = &self.rx_det
            && let Ok(d) = rx.try_recv()
        {
            self.rx_det = None;
            match d.img {
                Ok((c, dim)) => self.det_tex = Some((d.clave, ctx.load_texture("detalle", c, egui::TextureOptions::LINEAR), dim)),
                Err(e) => self.det_error = Some((d.clave, e)),
            }
        }
        if self.refiltrar {
            self.recalcular();
        }
        // imagen grande de la vista ampliada
        if let Some(i) = self.detalle
            && let Some(e) = self.todas.get(i)
            && self.det_pide != Some(e.clave)
            && self.rx_det.is_none()
        {
            self.det_pide = Some(e.clave);
            self.det_error = None;
            if logica::decodificable(&e.ruta) {
                let (tx, rx) = channel();
                self.rx_det = Some(rx);
                let (ruta, clave, ctx) = (e.ruta.clone(), e.clave, ctx.clone());
                std::thread::spawn(move || {
                    let img = logica::abrir(&ruta).map(|i| {
                        let dim = (i.width(), i.height());
                        let t = if i.width().max(i.height()) > 2400 { i.thumbnail(2400, 2400) } else { i }.to_rgba8();
                        (egui::ColorImage::from_rgba_unmultiplied([t.width() as usize, t.height() as usize], t.as_raw()), dim)
                    });
                    let _ = tx.send(Detalle { clave, img });
                    ctx.request_repaint();
                });
            }
        }
    }

    // ---- conversión ----

    fn convertir(&mut self, ctx: &egui::Context, rutas: Vec<PathBuf>) {
        if self.rx_lote.is_some() || rutas.is_empty() {
            return;
        }
        self.fin = None;
        self.total = rutas.len();
        self.hechas.clear();
        self.errores.clear();
        self.cancelar.store(false, Ordering::SeqCst);
        let (tx, rx) = channel();
        self.rx_lote = Some(rx);
        let c = &self.datos.conversion;
        let o = Opciones { formato: c.formato, calidad: c.calidad, tam: c.tam, carpeta: c.carpeta.clone() };
        let (cancelar, ctx) = (self.cancelar.clone(), ctx.clone());
        std::thread::spawn(move || {
            convertir::lote(rutas, &o, &cancelar, |ruta, res| {
                let _ = tx.send(Paso::Uno(ruta, res));
                ctx.request_repaint();
            });
            let _ = tx.send(Paso::Fin);
            ctx.request_repaint();
        });
    }

    fn sondear_lote(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.rx_lote else { return };
        let mut fin = false;
        while let Ok(p) = rx.try_recv() {
            match p {
                Paso::Uno(ruta, Ok((salida, bytes))) => {
                    self.ultima_salida = Some(salida.clone());
                    self.hechas.insert(ruta, (salida, bytes));
                }
                Paso::Uno(ruta, Err(e)) => {
                    self.errores.insert(ruta, e);
                }
                Paso::Fin => fin = true,
            }
        }
        if !fin {
            return;
        }
        self.rx_lote = None;
        let (ok, mal) = (self.hechas.len(), self.errores.len());
        // si algo quedó sin convertir, la selección se reduce a eso; si no, se conserva para otro formato
        if ok < self.total {
            self.seleccion.retain(|r| !self.hechas.contains_key(r));
        }
        if self.escaneo.is_some() {
            self.escanear(ctx); // el recorrido en marcha pudo pasar antes de que existieran los archivos nuevos
        } else {
            logica::anexar(&mut self.todas, &self.datos.carpetas, self.hechas.values().map(|h| h.0.clone()).collect());
            self.refiltrar = true;
        }
        let frase = if mal > 0 {
            format!("{mal} {}", self.t("could not be converted. Retry them.", "no se pudieron convertir. Reinténtalas."))
        } else if ok < self.total {
            format!("{ok} {}", self.t("new. Stopped; they are kept.", "nuevas. Detenido; se conservan."))
        } else if ok == 1 {
            self.t("1 new. Your original is untouched.", "1 nueva. Tu original, intacto.").to_string()
        } else {
            format!("{ok} {}", self.t("new. Your originals are untouched.", "nuevas. Tus originales, intactos."))
        };
        if mal > 0 {
            self.aviso.error(format!("{ok} {} · {frase}", self.t("new", "nuevas")));
        } else {
            self.aviso.ok(frase.clone());
        }
        self.fin = Some((ctx.input(|i| i.time), frase));
    }

    fn alternar_seleccion(&mut self, ruta: &Path) {
        if !self.seleccion.remove(ruta) {
            self.seleccion.insert(ruta.to_path_buf());
        }
    }

    /// Imágenes sueltas: su carpeta entra en la biblioteca y ellas quedan seleccionadas para convertir.
    fn agregar_imagenes(&mut self, ctx: &egui::Context, archivos: Vec<PathBuf>) {
        for d in archivos.iter().filter_map(|a| a.parent()) {
            if !self.datos.carpetas.iter().any(|c| d.starts_with(c)) {
                self.agregar_carpeta(ctx, d.to_path_buf());
            }
        }
        let imagenes: Vec<PathBuf> = archivos.into_iter().filter(|a| logica::decodificable(a)).collect();
        if imagenes.is_empty() {
            return;
        }
        self.detalle = None;
        self.seleccion.extend(imagenes.iter().cloned());
        if self.datos.conversion.auto {
            self.convertir(ctx, imagenes);
        }
    }

    fn pedir_imagenes(&mut self, ctx: &egui::Context) {
        if let Some(f) = rfd::FileDialog::new().add_filter(self.t("Images", "Imágenes"), &logica::IMAGENES).pick_files() {
            self.agregar_imagenes(ctx, f);
        }
    }

    fn mostrar_en_explorador(&self, p: &Path) {
        if cfg!(windows) {
            let _ = std::process::Command::new("explorer.exe").arg(format!("/select,{}", p.display())).spawn();
        } else {
            self.abrir_archivo(p.parent().unwrap_or(p));
        }
    }

    fn abrir_archivo(&self, p: &Path) {
        let _ = std::process::Command::new(if cfg!(windows) { "explorer.exe" } else { "xdg-open" }).arg(p).spawn();
    }

    fn alternar_favorito(&mut self, ruta: &Path) {
        let k = logica::clave_ruta(ruta);
        if !self.datos.favoritos.remove(&k) {
            self.datos.favoritos.insert(k);
        }
        self.sucio = true;
        if self.filtro.solo_favoritos {
            self.refiltrar = true;
        }
    }

    fn quitar_carpeta(&mut self, ctx: &egui::Context, n: usize) {
        if n < self.datos.carpetas.len() {
            self.datos.carpetas.remove(n);
            self.sucio = true;
            self.escanear(ctx);
            self.aviso.ok(self.t("Folder removed from the library. Your files were not touched.", "Carpeta quitada de la biblioteca. Tus archivos no se tocaron."));
        }
    }

    // ---- interfaz ----

    fn barra_superior(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let ancho = (ui.ctx().content_rect().width() * 0.4).clamp(130.0, 420.0);
        let idioma0 = self.idioma;
        let mut idioma = self.idioma;
        let (hint, id) = (self.t("Search by name…  (Ctrl+F)", "Buscar por nombre…  (Ctrl+F)").to_string(), self.id_buscar);
        let mut cambio = false;
        egui::Panel::top("barra").exact_size(60.0).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(12.0);
                if let Some(t) = self.arte.get("nombre") {
                    let s = t.size_vec2();
                    ui.add(egui::Image::from_texture((t.id(), s * (26.0 / s.y))).tint(p.texto).alt_text(MARCA.nombre));
                }
                ui.add_space(14.0);
                let r = ui.add(egui::TextEdit::singleline(&mut self.filtro.texto).id(id).hint_text(hint).desired_width(ancho).margin(egui::Margin::symmetric(14, 8)));
                cambio = r.changed();
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(6.0);
                    ui.selectable_value(&mut idioma, Idioma::Es, "ES");
                    ui.selectable_value(&mut idioma, Idioma::En, "EN");
                });
            });
        });
        if cambio {
            self.refiltrar = true;
        }
        if idioma != idioma0 {
            self.idioma = idioma;
            self.sucio = true;
        }
    }

    fn pie(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let idioma = self.idioma;
        let escaneando = self.escaneo.is_some();
        let lote = self.rx_lote.is_some().then(|| format!("{} {} / {}", idioma.t("Converting…", "Convirtiendo…"), self.hechas.len() + self.errores.len(), self.total));
        let resumen = format!("{} / {} {}", self.filtrado.len(), self.todas.len(), idioma.t("files", "archivos"));
        egui::Panel::bottom("pie").show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(l) = lote {
                    ui.spinner();
                    ui.label(RichText::new(l).color(p.texto2));
                } else if escaneando {
                    ui.spinner();
                    ui.label(RichText::new(format!("{}  {}", idioma.t("Scanning…", "Escaneando…"), resumen)).color(p.texto2));
                } else {
                    self.aviso.mostrar(ui);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(resumen).color(p.texto2).size(12.0));
                    });
                }
            });
        });
    }

    fn fila_lateral(&self, ui: &mut egui::Ui, icono: &str, texto: &str, n: Option<usize>, activo: bool) -> egui::Response {
        let p = Paleta::actual(ui.ctx());
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, activo, texto));
        if activo || resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r, CornerRadius::same(20), if activo { p.superficie } else { p.tenue() });
        }
        if let Some(t) = self.arte.get(icono) {
            let rc = Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(15.0, 15.0));
            egui::Image::from_texture((t.id(), rc.size())).tint(if activo { p.texto } else { p.texto2 }).paint_at(ui, rc);
        }
        let fuente = FontId::new(14.5, FontFamily::Name(if activo { comun::FAMILIA_SEMI } else { "medio" }.into()));
        let ancho_n = n.map_or(0.0, |n| ui.painter().layout_no_wrap(n.to_string(), FontId::proportional(13.0), p.texto2).size().x + 10.0);
        if let Some(n) = n {
            ui.painter().text(pos2(r.right() - 12.0, r.center().y), egui::Align2::RIGHT_CENTER, n.to_string(), FontId::proportional(13.0), p.texto2);
        }
        let g = recortar(ui.painter(), texto.to_string(), fuente, p.texto, (r.width() - 46.0 - ancho_n).max(10.0));
        ui.painter().galley(pos2(r.left() + 36.0, r.center().y - g.size().y / 2.0), g, p.texto);
        resp
    }

    fn lateral(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let ctx = ui.ctx().clone();
        let idioma = self.idioma;
        let mut tipo = self.filtro.tipo;
        let mut favs = self.filtro.solo_favoritos;
        let mut etq = self.filtro.etiqueta.clone();
        let (mut agregar, mut refrescar) = (false, false);
        let mut quitar = None;
        let n_fav = self.datos.favoritos.len();
        egui::Panel::left("lateral").default_size(212.0).size_range(160.0..=280.0).resizable(true).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let total: usize = self.conteos.iter().sum();
                ui.add_space(4.0);
                if self.fila_lateral(ui, "galeria", idioma.t("All", "Todo"), Some(total), tipo.is_none() && !favs && etq.is_none()).clicked() {
                    tipo = None;
                    favs = false;
                    etq = None;
                }
                for (t, ico, en, es, n) in [(Tipo::Imagen, "signo", "Images", "Imágenes", self.conteos[0]), (Tipo::Video, "convertir", "Videos", "Vídeos", self.conteos[1]), (Tipo::Otro, "intacto", "Other", "Otros", self.conteos[2])] {
                    if self.fila_lateral(ui, ico, idioma.t(en, es), Some(n), tipo == Some(t)).clicked() {
                        tipo = if tipo == Some(t) { None } else { Some(t) };
                    }
                }
                if self.fila_lateral(ui, "favorita", idioma.t("Favorites", "Favoritos"), Some(n_fav), favs).clicked() {
                    favs = !favs;
                }
                if !self.etiquetas_cont.is_empty() {
                    ui.add_space(8.0);
                    ui.label(RichText::new(idioma.t("Tags", "Etiquetas")).size(13.0).color(p.texto2));
                    for (t, n) in self.etiquetas_cont.iter().take(40) {
                        if self.fila_lateral(ui, "etiqueta", t, Some(*n), etq.as_deref() == Some(t.as_str())).clicked() {
                            etq = if etq.as_deref() == Some(t.as_str()) { None } else { Some(t.clone()) };
                        }
                    }
                }
                ui.add_space(8.0);
                ui.label(RichText::new(idioma.t("Folders", "Carpetas")).size(13.0).color(p.texto2));
                for (i, c) in self.datos.carpetas.iter().enumerate() {
                    let nombre = c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| c.display().to_string());
                    ui.horizontal(|ui| {
                        let w = ui.available_width() - 34.0;
                        ui.scope(|ui| {
                            ui.set_width(w);
                            let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                            ui.painter().text(pos2(r.left() + 16.0, r.center().y), egui::Align2::CENTER_CENTER, ic::CARPETA.to_string(), FontId::new(17.0, FontFamily::Name(comun::FAMILIA_ICONOS.into())), p.texto2);
                            let g = recortar(ui.painter(), nombre.clone(), FontId::proportional(14.0), p.texto, (w - 36.0).max(10.0));
                            ui.painter().galley(pos2(r.left() + 32.0, r.center().y - g.size().y / 2.0), g, p.texto);
                            resp.on_hover_text(c.display().to_string());
                        });
                        if ui.add(egui::Button::new(comun::icono(ic::CERRAR, 13.0)).frame(false)).on_hover_text(idioma.t("Remove from library (files stay)", "Quitar de la biblioteca (los archivos se quedan)")).clicked() {
                            quitar = Some(i);
                        }
                    });
                }
                ui.add_space(4.0);
                agregar = ui.button(idioma.t("Add folder…", "Añadir carpeta…")).clicked();
                ui.add_enabled_ui(!self.datos.carpetas.is_empty(), |ui| {
                    refrescar = ui.button(idioma.t("Rescan", "Volver a escanear")).clicked();
                });
            });
        });
        if tipo != self.filtro.tipo || favs != self.filtro.solo_favoritos || etq != self.filtro.etiqueta {
            self.filtro.tipo = tipo;
            self.filtro.solo_favoritos = favs;
            self.filtro.etiqueta = etq;
            self.refiltrar = true;
        }
        if agregar {
            self.pedir_carpeta(&ctx);
        }
        if refrescar {
            self.escanear(&ctx);
        }
        if let Some(i) = quitar {
            self.quitar_carpeta(&ctx, i);
        }
    }

    fn rejilla(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let idioma = self.idioma;
        // barra de herramientas
        let mut orden = self.filtro.orden;
        let mut lado = self.datos.lado;
        let mut todas = false;
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("orden")
                .selected_text(match orden {
                    Orden::Reciente => idioma.t("Newest", "Más recientes"),
                    Orden::Nombre => idioma.t("Name", "Nombre"),
                    Orden::Tamano => idioma.t("Size", "Tamaño"),
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut orden, Orden::Reciente, idioma.t("Newest", "Más recientes"));
                    ui.selectable_value(&mut orden, Orden::Nombre, idioma.t("Name", "Nombre"));
                    ui.selectable_value(&mut orden, Orden::Tamano, idioma.t("Size", "Tamaño"));
                });
            ui.add(egui::Slider::new(&mut lado, 100.0..=280.0).show_value(false)).on_hover_text(idioma.t("Thumbnail size", "Tamaño de miniaturas"));
            let hay = self.filtro.tipo.is_some() || self.filtro.solo_favoritos || self.filtro.etiqueta.is_some() || !self.filtro.texto.is_empty();
            if hay && ui.button(idioma.t("Clear filters", "Quitar filtros")).clicked() {
                self.filtro.tipo = None;
                self.filtro.solo_favoritos = false;
                self.filtro.etiqueta = None;
                self.filtro.texto.clear();
                self.refiltrar = true;
            }
            todas = ui.button(idioma.t("Select all", "Seleccionar todo")).on_hover_text(idioma.t("Select every image shown, to convert it (Ctrl+A)", "Selecciona las imágenes que se ven, para convertirlas (Ctrl+A)")).clicked();
        });
        if todas {
            self.seleccionar_visto();
        }
        if orden != self.filtro.orden {
            self.filtro.orden = orden;
            self.refiltrar = true;
            self.sucio = true;
        }
        if lado != self.datos.lado {
            self.datos.lado = lado;
            self.sucio = true;
        }
        if self.filtrado.is_empty() {
            let sin = format!("0 {} {}. {}", idioma.t("of", "de"), self.todas.len(), idioma.t("Try another word or clear the filters.", "Prueba otra palabra o quita los filtros."));
            let (ico, titulo, texto) = if self.todas.is_empty() && self.escaneo.is_some() {
                (ic::IMAGEN, idioma.t("Gathering your folders…", "Juntando tus carpetas…"), idioma.t("Nothing leaves this computer.", "Nada sale de este equipo."))
            } else if self.todas.is_empty() {
                (ic::CARPETA, idioma.t("Nothing to gather yet", "Aún no hay qué juntar"), idioma.t("The folders you added have 0 files.", "Las carpetas que añadiste tienen 0 archivos."))
            } else {
                (ic::BUSCAR, idioma.t("No matches", "Sin resultados"), sin.as_str())
            };
            comun::vacio(ui, ico, titulo, texto, "");
            return;
        }
        let gap = 4.0;
        let ancho = ui.available_width();
        let razon = |i: &usize| {
            let e = &self.todas[*i];
            self.razones.get(&e.clave).copied().unwrap_or(if e.tipo == Tipo::Imagen { 1.33 } else { 1.0 }).clamp(0.45, 3.0)
        };
        let razones: Vec<f32> = self.filtrado.iter().map(razon).collect();
        let filas = logica::filas(&razones, ancho, lado, gap);
        let total = filas.iter().map(|f| f.2 + gap).sum::<f32>();
        let mut visibles: Vec<(u64, PathBuf)> = vec![];
        let mut claves = HashSet::new();
        let mut abrir = None;
        let mut fav = None;
        let mut marcar = None;
        let ctrl = ui.input(|i| i.modifiers.command);
        let mut menu: Option<(usize, u8)> = None;
        let ahora = ui.input(|i| i.time);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_viewport(ui, |ui, vista| {
            // 100 px de más abajo para que la barra flotante no tape la última fila
            let (r, _) = ui.allocate_exact_size(vec2(ancho, total + 100.0), Sense::hover());
            let mut y = 0.0;
            for &(desde, hasta, h) in &filas {
                let arriba = y;
                y += h + gap;
                if arriba + h < vista.min.y {
                    continue;
                }
                if arriba > vista.max.y {
                    break;
                }
                let mut x = r.left();
                for pos in desde..hasta {
                    let idx = self.filtrado[pos];
                    let e = &self.todas[idx];
                    claves.insert(e.clave);
                    let w = razones[pos] * h;
                    let cuadro = Rect::from_min_size(pos2(x, r.top() + arriba), vec2(w, h));
                    x += w + gap;
                    let resp = ui.interact(cuadro, egui::Id::unique(("celda", idx)), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &e.nombre));
                    let es_fav = self.datos.favoritos.contains(&logica::clave_ruta(&e.ruta));
                    let elegida = self.seleccion.contains(&e.ruta);
                    let pintor = ui.painter().clone();
                    pintor.rect_filled(cuadro, CornerRadius::same(3), if elegida { p.gota } else { p.superficie });
                    let (dentro, radio) = if elegida { (cuadro.shrink(8.0), CornerRadius::same(16)) } else { (cuadro, CornerRadius::same(3)) };
                    match self.texturas.get(&e.clave) {
                        Some(Some(tex)) => {
                            let s = tex.size_vec2();
                            let f = (dentro.width() / s.x).max(dentro.height() / s.y);
                            let vis = vec2(dentro.width() / (s.x * f), dentro.height() / (s.y * f));
                            let uv = Rect::from_center_size(pos2(0.5, 0.5), vis);
                            egui::Image::from_texture(egui::load::SizedTexture::new(tex.id(), s)).uv(uv).corner_radius(radio).paint_at(ui, dentro);
                        }
                        otro => {
                            let (ico, msg) = match (e.tipo, otro) {
                                (Tipo::Video, _) => (ICO_PELICULA, None),
                                (Tipo::Imagen, Some(None)) => (ic::AVISO, Some(idioma.t("Can't preview", "Sin vista previa"))),
                                (Tipo::Imagen, _) => (ic::IMAGEN, None),
                                _ => (ICO_ARCHIVO_VACIO, None),
                            };
                            let ext = e.ruta.extension().map(|x| x.to_string_lossy().to_uppercase()).unwrap_or_default();
                            pintor.text(cuadro.center() - vec2(0.0, 18.0), egui::Align2::CENTER_CENTER, ico.to_string(), FontId::new(30.0, FontFamily::Name(comun::FAMILIA_ICONOS.into())), p.texto2);
                            pintor.text(cuadro.center() + vec2(0.0, 10.0), egui::Align2::CENTER_CENTER, msg.map(String::from).unwrap_or(ext), FontId::proportional(12.5), p.texto2);
                            let g = recortar(&pintor, e.nombre.clone(), FontId::proportional(12.5), p.texto, w - 16.0);
                            pintor.galley(pos2(cuadro.center().x - g.size().x / 2.0, cuadro.bottom() - g.size().y - 8.0), g, p.texto);
                            if e.tipo == Tipo::Imagen && otro.is_none() && logica::decodificable(&e.ruta) {
                                visibles.push((e.clave, e.ruta.clone()));
                            }
                        }
                    }
                    if e.tipo == Tipo::Video {
                        let b = pintor.layout_no_wrap("▶".into(), FontId::proportional(11.0), Color32::WHITE);
                        let rb = Rect::from_min_size(cuadro.left_top() + vec2(8.0, 8.0), b.size() + vec2(8.0, 4.0));
                        pintor.rect_filled(rb, CornerRadius::same(5), Color32::from_black_alpha(150));
                        pintor.galley(rb.min + vec2(4.0, 2.0), b, Color32::WHITE);
                    }
                    if resp.has_focus() || (resp.hovered() && !elegida) {
                        pintor.rect_stroke(cuadro, CornerRadius::same(3), Stroke::new(2.0, p.texto), egui::StrokeKind::Inside);
                    }
                    if resp.hovered() || es_fav {
                        let rf = Rect::from_center_size(cuadro.right_top() + vec2(-18.0, 18.0), vec2(28.0, 28.0));
                        let rr = ui.interact(rf, egui::Id::unique(("fav", idx)), Sense::click());
                        let col = if es_fav { p.gota } else { Color32::WHITE };
                        ui.painter().circle_filled(rf.center(), 14.0, Color32::from_black_alpha(if rr.hovered() { 190 } else { 120 }));
                        ui.painter().text(rf.center(), egui::Align2::CENTER_CENTER, ICO_CORAZON.to_string(), FontId::new(17.0, FontFamily::Name(comun::FAMILIA_ICONOS.into())), col);
                        if rr.clicked() {
                            fav = Some(idx);
                        }
                        rr.on_hover_text(if es_fav { idioma.t("Remove from favorites", "Quitar de favoritos") } else { idioma.t("Add to favorites", "Añadir a favoritos") });
                    }
                    let convertible = logica::decodificable(&e.ruta);
                    if convertible && (resp.hovered() || !self.seleccion.is_empty()) {
                        let rm = Rect::from_center_size(cuadro.left_top() + vec2(18.0, 18.0), vec2(28.0, 28.0));
                        let rr = ui.interact(rm, egui::Id::unique(("marcar", idx)), Sense::click());
                        rr.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, elegida, &e.nombre));
                        let fondo = if elegida { p.gota } else { Color32::from_black_alpha(if rr.hovered() { 190 } else { 120 }) };
                        ui.painter().circle(rm.center(), 13.0, fondo, Stroke::new(2.0, if elegida { p.sobre_acento } else { Color32::WHITE }));
                        if elegida {
                            ui.painter().text(rm.center(), egui::Align2::CENTER_CENTER, ic::CHECK.to_string(), FontId::new(15.0, FontFamily::Name(comun::FAMILIA_ICONOS.into())), p.sobre_acento);
                        }
                        if rr.clicked() {
                            marcar = Some(idx);
                        }
                        if rr.clicked() && !elegida && !comun::menos_movimiento() {
                            self.caidas.push((cuadro.center(), ahora));
                        }
                        rr.on_hover_text(idioma.t("Select to convert (Ctrl+click)", "Seleccionar para convertir (Ctrl+clic)"));
                    }
                    if resp.clicked() && fav.is_none() && marcar.is_none() {
                        if ctrl && convertible {
                            marcar = Some(idx);
                        } else {
                            abrir = Some(idx);
                        }
                    }
                    let resp = resp.on_hover_text(e.ruta.display().to_string());
                    resp.context_menu(|ui| {
                        if convertible && ui.button(if elegida { idioma.t("Remove from selection", "Quitar de la selección") } else { idioma.t("Select to convert", "Seleccionar para convertir") }).clicked() {
                            marcar = Some(idx);
                            ui.close();
                        }
                        if ui.button(idioma.t("Show in Explorer", "Mostrar en el Explorador")).clicked() {
                            menu = Some((idx, 0));
                            ui.close();
                        }
                        if ui.button(idioma.t("Copy path", "Copiar ruta")).clicked() {
                            menu = Some((idx, 1));
                            ui.close();
                        }
                        if ui.button(idioma.t("Open", "Abrir")).clicked() {
                            menu = Some((idx, 2));
                            ui.close();
                        }
                    });
                }
            }
        });
        self.visibles = claves;
        // la cola contiene solo lo visible ahora; lo que ya no se ve deja de pedirse
        let lista: Vec<u64> = visibles.iter().map(|v| v.0).collect();
        if lista != self.cola_ultima {
            let (m, cv) = &*self.cola;
            if let Ok(mut q) = m.lock() {
                q.clear();
                q.extend(visibles.into_iter().rev().map(|(clave, ruta)| Peticion { ruta, clave }));
                cv.notify_all();
            }
            self.cola_ultima = lista;
        }
        if let Some(i) = fav {
            let r = self.todas[i].ruta.clone();
            self.alternar_favorito(&r);
        }
        if let Some(i) = marcar {
            self.foco = Some(i);
            let r = self.todas[i].ruta.clone();
            self.alternar_seleccion(&r);
        }
        if let Some(i) = abrir {
            self.foco = Some(i);
            self.detalle = Some(i);
        }
        if let Some((i, a)) = menu {
            let r = self.todas[i].ruta.clone();
            match a {
                0 => self.mostrar_en_explorador(&r),
                1 => {
                    ui.ctx().copy_text(r.display().to_string());
                    self.aviso.ok(self.t("Path copied", "Ruta copiada"));
                }
                _ => self.abrir_archivo(&r),
            }
        }
    }

    fn seleccionar_visto(&mut self) {
        self.seleccion.extend(self.filtrado.iter().map(|&i| &self.todas[i].ruta).filter(|r| logica::decodificable(r)).cloned());
    }

    fn panel_convertir(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let ctx = ui.ctx().clone();
        let idioma = self.idioma;
        let corriendo = self.rx_lote.is_some();
        let mut c = self.datos.conversion.clone();
        let nota = |ui: &mut egui::Ui, t: &str| {
            ui.label(RichText::new(t).color(p.texto2).size(12.0));
        };
        let bytes: u64 = self.todas.iter().filter(|e| self.seleccion.contains(&e.ruta)).map(|e| e.bytes).sum();
        let (mut soltar, mut convertir, mut reintentar, mut abrir) = (false, false, false, false);
        egui::Panel::right("convertir").default_size(280.0).size_range(230.0..=340.0).resizable(true).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(4.0);
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        let t = format!("{} {} · {}", self.seleccion.len(), idioma.t("selected", "seleccionadas"), logica::tamano_legible(bytes));
                        ui.add(egui::Label::new(RichText::new(t).strong()).truncate());
                    },
                    |ui| soltar = ui.add(egui::Button::new(comun::icono(ic::CERRAR, 13.0)).frame(false)).on_hover_text(idioma.t("Clear selection (Esc)", "Quitar selección (Esc)")).clicked(),
                );
                ui.add_enabled_ui(!corriendo, |ui| {
                    ui.label(RichText::new(idioma.t("Convert to", "Convertir a")).strong());
                    ui.horizontal_wrapped(|ui| {
                        for f in Formato::TODOS {
                            ui.selectable_value(&mut c.formato, f, f.nombre());
                        }
                    });
                    if matches!(c.formato, Formato::Jpg | Formato::Pdf) {
                        ui.add(egui::Slider::new(&mut c.calidad, 1..=100).text(idioma.t("Quality", "Calidad")));
                    }
                    match c.formato {
                        Formato::Jpg => {}
                        Formato::Pdf => nota(ui, idioma.t("One PDF per image, 300 dpi.", "Un PDF por imagen, 300 ppp.")),
                        Formato::Webp => nota(ui, idioma.t("Lossless WEBP.", "WEBP sin pérdida.")),
                        Formato::Ico => nota(ui, idioma.t("Icons are limited to 256 px.", "Los iconos se limitan a 256 px.")),
                        Formato::Png | Formato::Tiff | Formato::Bmp => nota(ui, idioma.t("Lossless.", "Sin pérdida.")),
                        Formato::Gif => nota(ui, idioma.t("256 colors; first frame only.", "256 colores; solo el primer fotograma.")),
                    }
                    if c.formato.sin_alfa() {
                        nota(ui, idioma.t("Transparency becomes white.", "La transparencia pasa a blanco."));
                    }

                    ui.add_space(6.0);
                    ui.label(RichText::new(idioma.t("Size", "Tamaño")).strong());
                    let modo = match c.tam {
                        Tam::Original => 0,
                        Tam::Caber { .. } => 1,
                        Tam::Porcentaje(_) => 2,
                    };
                    let mut nuevo = modo;
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut nuevo, 0, "Original");
                        ui.selectable_value(&mut nuevo, 1, idioma.t("Fit in", "Ajustar a"));
                        ui.selectable_value(&mut nuevo, 2, idioma.t("Percent", "Porcentaje"));
                    });
                    if nuevo != modo {
                        c.tam = [Tam::Original, Tam::Caber { w: 1920, h: 1080 }, Tam::Porcentaje(50)][nuevo];
                    }
                    match &mut c.tam {
                        Tam::Caber { w, h } => {
                            ui.horizontal(|ui| {
                                ui.add(egui::DragValue::new(w).range(1..=20000).suffix(" px"));
                                ui.label("×");
                                ui.add(egui::DragValue::new(h).range(1..=20000).suffix(" px"));
                            });
                            nota(ui, idioma.t("Keeps proportions, never enlarges.", "Mantiene proporciones y nunca agranda."));
                        }
                        Tam::Porcentaje(pc) => {
                            ui.add(egui::Slider::new(pc, 1..=200).suffix(" %"));
                        }
                        Tam::Original => {}
                    }

                    ui.add_space(6.0);
                    ui.label(RichText::new(idioma.t("Save to", "Guardar en")).strong());
                    if ui.selectable_label(c.carpeta.is_none(), idioma.t("Next to the original", "Junto al original")).clicked() {
                        c.carpeta = None;
                    }
                    let texto = match &c.carpeta {
                        Some(d) => format!("{}: {}", idioma.t("Folder", "Carpeta"), d.file_name().map_or(d.display().to_string(), |n| n.to_string_lossy().into_owned())),
                        None => idioma.t("Choose a folder…", "Elegir carpeta…").to_string(),
                    };
                    let texto = if texto.chars().count() > 28 { format!("{}…", texto.chars().take(27).collect::<String>()) } else { texto };
                    let r = ui.selectable_label(c.carpeta.is_some(), texto);
                    let r = if let Some(d) = &c.carpeta { r.on_hover_text(d.display().to_string()) } else { r };
                    if r.clicked()
                        && let Some(d) = rfd::FileDialog::new().pick_folder()
                    {
                        c.carpeta = Some(d);
                    }
                    ui.checkbox(&mut c.auto, idioma.t("Convert images as soon as I drop them", "Convertir las imágenes al soltarlas"));
                    nota(ui, idioma.t("Originals are never overwritten: name (1).ext is used if needed.", "Nunca se sobrescribe un original: si hace falta se usa nombre (1).ext."));
                });

                ui.add_space(6.0);
                if corriendo {
                    let hechas = self.hechas.len() + self.errores.len();
                    ui.add(egui::ProgressBar::new(hechas as f32 / self.total.max(1) as f32).fill(p.gota).desired_height(8.0));
                    if ui.button(idioma.t("Cancel", "Cancelar")).clicked() {
                        self.cancelar.store(true, Ordering::SeqCst);
                    }
                } else {
                    ui.horizontal_wrapped(|ui| {
                        if self.errores.is_empty() {
                            convertir = comun::boton_primario(ui, &format!("{}  ({} {})", idioma.t("Convert", "Convertir"), self.seleccion.len(), c.formato.nombre())).on_hover_text("Ctrl+Enter").clicked();
                        } else {
                            reintentar = comun::boton_primario(ui, &format!("{}  ({})", idioma.t("Retry failed", "Reintentar"), self.errores.len())).clicked();
                            convertir = ui.button(idioma.t("Convert selection", "Convertir selección")).on_hover_text("Ctrl+Enter").clicked();
                        }
                        abrir = self.ultima_salida.is_some() && ui.button(idioma.t("Open folder", "Abrir carpeta")).clicked();
                    });
                }
                if !self.hechas.is_empty() {
                    let salida: u64 = self.hechas.values().map(|h| h.1).sum();
                    ui.label(RichText::new(format!("{} {} → {}", self.hechas.len(), idioma.t("converted", "convertidas"), logica::tamano_legible(salida))).color(p.exito));
                }
                for (r, e) in self.errores.iter().take(20) {
                    let nombre = r.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    ui.add(egui::Label::new(RichText::new(format!("{nombre}: {e}")).color(p.peligro).size(12.0)).truncate()).on_hover_text(format!("{}\n{e}", r.display()));
                }
            });
        });
        if c != self.datos.conversion {
            self.datos.conversion = c;
            self.sucio = true;
        }
        if soltar {
            self.opciones = false;
            self.quitar_seleccion();
        }
        if convertir {
            self.convertir(&ctx, self.seleccion.iter().cloned().collect());
        }
        if reintentar {
            self.convertir(&ctx, self.errores.keys().cloned().collect());
        }
        if abrir && let Some(s) = &self.ultima_salida {
            self.mostrar_en_explorador(s);
        }
    }

    fn panel_detalle(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let idioma = self.idioma;
        let Some(i) = self.foco.filter(|i| self.filtrado.contains(i)).or_else(|| self.filtrado.first().copied()) else { return };
        let e = self.todas[i].clone();
        let medida = *self.medidas.entry(e.clave).or_insert_with(|| image::image_dimensions(&e.ruta).ok());
        let tex = self.texturas.get(&e.clave).and_then(|t| t.clone());
        egui::Panel::right("detalles").exact_size(250.0).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let w = ui.available_width() - 12.0;
                ui.add_space(8.0);
                if let Some(t) = &tex {
                    let s = t.size_vec2();
                    let f = (w / s.x).min(240.0 / s.y);
                    ui.add(egui::Image::from_texture((t.id(), s * f)).corner_radius(CornerRadius::same(14)));
                    ui.add_space(10.0);
                }
                ui.add(egui::Label::new(RichText::new(&e.nombre).font(FontId::new(15.0, FontFamily::Name(comun::FAMILIA_SEMI.into())))).wrap());
                ui.add_space(8.0);
                let carpeta = e.ruta.parent().and_then(|c| c.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let tipo = e.ruta.extension().map(|x| x.to_string_lossy().to_uppercase()).unwrap_or_default();
                let filas = [
                    (idioma.t("Dimensions", "Medida"), medida.map(|(w, h)| format!("{w} × {h}"))),
                    (idioma.t("Type", "Tipo"), Some(tipo)),
                    (idioma.t("Size", "Peso"), Some(logica::tamano_legible(e.bytes))),
                    (idioma.t("Date", "Fecha"), Some(logica::fecha_legible(e.fecha))),
                    (idioma.t("Folder", "Carpeta"), Some(carpeta)),
                ];
                for (k, v) in filas {
                    let Some(v) = v else { continue };
                    egui::Sides::new().shrink_right().show(
                        ui,
                        |ui| {
                            ui.label(RichText::new(k).color(p.texto2));
                        },
                        |ui| {
                            ui.add(egui::Label::new(v).truncate());
                        },
                    );
                }
            });
        });
    }

    /// La barra mandarina: lo elegido cae en ella como gotas y al convertir se juntan en una.
    fn barra_gotas(&mut self, ctx: &egui::Context, zona: Rect) {
        let p = Paleta::actual(ctx);
        let idioma = self.idioma;
        let ahora = ctx.input(|i| i.time);
        let corriendo = self.rx_lote.is_some();
        let fin = self.fin.as_ref().filter(|f| ahora - f.0 < 4.0).map(|f| f.1.clone());
        if self.seleccion.is_empty() && !corriendo && self.errores.is_empty() && fin.is_none() {
            self.caidas.clear();
            return;
        }
        let ancho = (zona.width() - 24.0).clamp(280.0, 640.0);
        let barra = Rect::from_center_size(pos2(zona.center().x, zona.bottom() - 54.0), vec2(ancho, 64.0));
        let (amplia, justa) = (ancho >= 540.0, ancho < 420.0);
        let (mut convertir, mut reintentar, mut cancelar, mut abrir, mut soltar, mut opciones) = (false, false, false, false, false, false);
        let mut formato = self.datos.conversion.formato;
        egui::Area::new(egui::Id::unique("barra-gotas")).order(egui::Order::Foreground).fixed_pos(barra.min).show(ctx, |ui| {
            let pintor = ui.painter().clone();
            // gotas que caen desde las miniaturas y se funden con la barra
            let libre = ui.clip_rect();
            let arriba = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::unique("caidas")));
            self.caidas.retain(|c| ahora - c.1 < 0.6);
            for (origen, t0) in &self.caidas {
                let t = ((ahora - t0) / 0.6) as f32;
                let destino = pos2(barra.center().x, barra.top() + 24.0);
                let q = origen.lerp(destino, t * t);
                gotas::pintar(&arriba.with_clip_rect(libre), destino, 24.0, q, 20.0 - 6.0 * t, p.gota);
            }
            pintor.rect_filled(barra, CornerRadius::same(32), p.gota);
            ui.allocate_rect(barra, Sense::hover());
            let interior = barra.shrink2(vec2(20.0, 8.0));
            let mut hijo = ui.new_child(egui::UiBuilder::new().max_rect(interior).layout(Layout::left_to_right(Align::Center)));
            let ui = &mut hijo;
            ui.visuals_mut().widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.sobre_acento);
            let w = &mut ui.visuals_mut().widgets;
            for v in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                v.weak_bg_fill = Color32::TRANSPARENT;
                v.bg_fill = Color32::TRANSPARENT;
                v.bg_stroke = Stroke::NONE;
                v.fg_stroke = Stroke::new(1.0, p.sobre_acento);
            }
            w.hovered.bg_stroke = Stroke::new(1.5, p.sobre_acento);
            ui.visuals_mut().selection.bg_fill = p.sobre_acento;
            ui.visuals_mut().selection.stroke = Stroke::new(1.0, p.gota);
            let semi = |t: String| RichText::new(t).font(FontId::new(15.0, FontFamily::Name(comun::FAMILIA_SEMI.into())));
            let pildora = |t: &str| egui::Button::new(RichText::new(t).color(Color32::WHITE).font(FontId::new(15.0, FontFamily::Name(comun::FAMILIA_SEMI.into())))).fill(p.sobre_acento).min_size(vec2(0.0, 44.0)).corner_radius(CornerRadius::same(22));
            if corriendo || fin.is_some() {
                // cada archivo convertido es una gota que se suma a la grande
                let hechas = (self.hechas.len() + self.errores.len()) as f32;
                let parte = if corriendo { hechas / self.total.max(1) as f32 } else { 1.0 };
                let (r, _) = ui.allocate_exact_size(vec2(76.0, 44.0), Sense::hover());
                let grande = pos2(r.left() + 20.0, r.center().y);
                let fase = if corriendo && !comun::menos_movimiento() { ((ahora / 0.8).fract()) as f32 } else { 1.0 };
                gotas::pintar(&pintor, grande, 11.0 + 9.0 * parte, grande + vec2(48.0 * (1.0 - fase * fase), 0.0), 7.0 * (1.0 - 0.6 * fase), p.sobre_acento);
                let texto = match &fin {
                    Some(f) if !corriendo => f.clone(),
                    _ => format!("{} {} {} {} {}", hechas as usize, idioma.t("of", "de"), self.total, idioma.t("to", "a"), formato.nombre()),
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if corriendo {
                        cancelar = ui.add(pildora(idioma.t("Cancel", "Cancelar"))).clicked();
                    } else if self.ultima_salida.is_some() {
                        abrir = ui.add(pildora(idioma.t("Open folder", "Abrir carpeta"))).clicked();
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(semi(texto.clone())).truncate()).on_hover_text(texto);
                    });
                });
            } else {
                let n = self.seleccion.len();
                let texto = if justa {
                    (n.max(self.errores.len())).to_string()
                } else if !self.errores.is_empty() {
                    format!("{} {}", self.errores.len(), idioma.t("failed", "con error"))
                } else if n == 1 {
                    idioma.t("1 picked", "1 elegida").to_string()
                } else {
                    format!("{n} {}", idioma.t("picked", "elegidas"))
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.errores.is_empty() {
                        convertir = ui.add(pildora(idioma.t("Convert", "Convertir"))).on_hover_text("Ctrl+Enter").clicked();
                    } else {
                        reintentar = ui.add(pildora(idioma.t("Retry", "Reintentar"))).clicked();
                    }
                    let aj = ui.add(egui::Button::new(comun::icono(ic::AJUSTES, 19.0).color(p.sobre_acento)).min_size(vec2(40.0, 44.0)));
                    opciones = aj.on_hover_text(idioma.t("All formats, size and folder", "Todos los formatos, tamaño y carpeta")).clicked();
                    if amplia {
                        for f in [Formato::Pdf, Formato::Webp, Formato::Png, Formato::Jpg] {
                            ui.selectable_value(&mut formato, f, f.nombre());
                        }
                    } else if !justa {
                        ui.label(semi(formato.nombre().to_string()));
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        soltar = ui.add(egui::Button::new(comun::icono(ic::CERRAR, 14.0).color(p.sobre_acento)).min_size(vec2(28.0, 44.0))).on_hover_text(idioma.t("Clear selection (Esc)", "Quitar selección (Esc)")).clicked();
                        ui.add(egui::Label::new(semi(texto)).truncate());
                    });
                });
            }
        });
        if formato != self.datos.conversion.formato {
            self.datos.conversion.formato = formato;
            self.sucio = true;
        }
        if opciones {
            self.opciones = !self.opciones;
        }
        if soltar {
            self.opciones = false;
            self.quitar_seleccion();
        }
        if convertir {
            self.convertir(ctx, self.seleccion.iter().cloned().collect());
        }
        if reintentar {
            self.convertir(ctx, self.errores.keys().cloned().collect());
        }
        if cancelar {
            self.cancelar.store(true, Ordering::SeqCst);
        }
        if abrir && let Some(s) = &self.ultima_salida {
            self.mostrar_en_explorador(s);
        }
        // sigue pintando mientras algo se mueve, y una vez más para retirar la frase
        if !self.caidas.is_empty() || (corriendo && !comun::menos_movimiento()) {
            ctx.request_repaint();
        } else if fin.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }

    fn quitar_seleccion(&mut self) {
        self.seleccion.clear();
        if self.rx_lote.is_none() {
            self.errores.clear();
            self.hechas.clear();
        }
    }

    fn vista_ampliada(&mut self, ui: &mut egui::Ui, i: usize) {
        let p = Paleta::actual(ui.ctx());
        let idioma = self.idioma;
        let e = self.todas[i].clone();
        let clave_ruta = logica::clave_ruta(&e.ruta);
        let es_fav = self.datos.favoritos.contains(&clave_ruta);
        let (mut cerrar, mut fav, mut mostrar, mut copiar, mut abrir, mut convertir) = (false, false, false, false, false, false);
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                cerrar = ui.button(comun::icono(ICO_ATRAS, 16.0)).on_hover_text(idioma.t("Back (Esc)", "Volver (Esc)")).clicked();
                ui.add(egui::Label::new(RichText::new(&e.nombre).heading().size(17.0)).truncate());
            },
            |ui| {
                abrir = ui.button(comun::icono(ICO_ABRIR, 16.0)).on_hover_text(idioma.t("Open with the default app", "Abrir con la app predeterminada")).clicked();
                copiar = ui.button(comun::icono(ic::COPIAR, 16.0)).on_hover_text(idioma.t("Copy path", "Copiar ruta")).clicked();
                mostrar = ui.button(comun::icono(ICO_CARPETA_ABIERTA, 16.0)).on_hover_text(idioma.t("Show in Explorer", "Mostrar en el Explorador")).clicked();
                let c = if es_fav { p.acento } else { p.texto2 };
                fav = ui.button(comun::icono(ICO_CORAZON, 16.0).color(c)).on_hover_text(idioma.t("Favorite (F)", "Favorito (F)")).clicked();
                convertir = logica::decodificable(&e.ruta) && ui.button(idioma.t("Convert…", "Convertir…")).clicked();
            },
        );
        let pie_h = 124.0;
        let alto_img = (ui.available_height() - pie_h).max(90.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), alto_img), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::same(12), p.tenue());
        let tex = match &self.det_tex {
            Some((c, t, dim)) if *c == e.clave => Some((t.clone(), *dim)),
            _ => self.texturas.get(&e.clave).and_then(|t| t.clone()).map(|t| (t, (0, 0))),
        };
        let mut dim_real = None;
        match tex {
            Some((t, dim)) => {
                let s = t.size_vec2();
                let f = ((r.width() - 16.0) / s.x).min((r.height() - 16.0) / s.y);
                let f = if dim.0 > 0 { f.min(1.0 * dim.0 as f32 / s.x) } else { f };
                dim_real = (dim.0 > 0).then_some(dim);
                let rect = Rect::from_center_size(r.center(), s * f);
                egui::Image::from_texture(egui::load::SizedTexture::new(t.id(), s)).corner_radius(CornerRadius::same(6)).paint_at(ui, rect);
            }
            None => {
                let (ico, txt) = match (&self.det_error, e.tipo) {
                    (Some((c, _)), _) if *c == e.clave => (ic::AVISO, idioma.t("This file can't be previewed here.", "Este archivo no se puede previsualizar aquí.")),
                    (_, Tipo::Imagen) if logica::decodificable(&e.ruta) => (ic::IMAGEN, idioma.t("Loading…", "Cargando…")),
                    (_, Tipo::Video) => (ICO_PELICULA, idioma.t("Video: open it with your player.", "Vídeo: ábrelo con tu reproductor.")),
                    _ => (ICO_ARCHIVO_VACIO, idioma.t("No preview for this type.", "Sin vista previa para este tipo.")),
                };
                ui.painter().text(r.center() - vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, ico.to_string(), FontId::new(40.0, FontFamily::Name(comun::FAMILIA_ICONOS.into())), p.texto2);
                ui.painter().text(r.center() + vec2(0.0, 20.0), egui::Align2::CENTER_CENTER, txt, FontId::proportional(13.5), p.texto2);
            }
        }
        // anterior / siguiente dentro de lo filtrado
        let pos = self.filtrado.iter().position(|&x| x == i);
        let mut ir: Option<usize> = None;
        for (dx, ico, destino) in [(-1.0f32, ICO_IZQ, pos.and_then(|p| p.checked_sub(1))), (1.0, ICO_DER, pos.map(|p| p + 1).filter(|&p| p < self.filtrado.len()))] {
            let Some(d) = destino else { continue };
            let c = pos2(if dx < 0.0 { r.left() + 26.0 } else { r.right() - 26.0 }, r.center().y);
            let rf = Rect::from_center_size(c, vec2(36.0, 36.0));
            let rr = ui.interact(rf, egui::Id::unique(("nav", dx as i32)), Sense::click());
            ui.painter().circle_filled(c, 18.0, Color32::from_black_alpha(if rr.hovered() { 190 } else { 120 }));
            ui.painter().text(c, egui::Align2::CENTER_CENTER, ico.to_string(), FontId::new(18.0, FontFamily::Name(comun::FAMILIA_ICONOS.into())), Color32::WHITE);
            if rr.clicked() {
                ir = Some(self.filtrado[d]);
            }
        }
        // información y etiquetas
        let mut quitar_et = None;
        let mut anadir = false;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let dim = dim_real.map(|(w, h)| format!("{w}×{h} · ")).unwrap_or_default();
            ui.label(RichText::new(format!("{dim}{} · {}", logica::tamano_legible(e.bytes), logica::fecha_legible(e.fecha))).color(p.texto2).size(12.5));
            ui.add(egui::Label::new(RichText::new(e.ruta.display().to_string()).color(p.texto2).size(12.0)).truncate()).on_hover_text(e.ruta.display().to_string());
            ui.horizontal_wrapped(|ui| {
                let tags = self.datos.etiquetas.get(&clave_ruta).cloned().unwrap_or_default();
                for t in &tags {
                    if ui.button(format!("#{t}  ×")).on_hover_text(idioma.t("Remove tag", "Quitar etiqueta")).clicked() {
                        quitar_et = Some(t.clone());
                    }
                }
                let r = ui.add(egui::TextEdit::singleline(&mut self.nueva_etiqueta).hint_text(idioma.t("Add a tag…", "Añadir etiqueta…")).desired_width(170.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    anadir = true;
                    r.request_focus();
                }
                if ui.add_enabled(!self.nueva_etiqueta.trim().is_empty(), egui::Button::new(comun::icono(ic::MAS, 15.0))).on_hover_text(idioma.t("Add tag", "Añadir etiqueta")).clicked() {
                    anadir = true;
                }
            });
        });
        if anadir && let Some(t) = logica::normalizar_etiqueta(&self.nueva_etiqueta) {
            let l = self.datos.etiquetas.entry(clave_ruta.clone()).or_default();
            if !l.contains(&t) {
                l.push(t);
                l.sort();
            }
            self.nueva_etiqueta.clear();
            self.sucio = true;
            self.refiltrar = true;
        }
        if let Some(t) = quitar_et {
            if let Some(l) = self.datos.etiquetas.get_mut(&clave_ruta) {
                l.retain(|x| *x != t);
                if l.is_empty() {
                    self.datos.etiquetas.remove(&clave_ruta);
                }
            }
            self.sucio = true;
            self.refiltrar = true;
        }
        let ctx = ui.ctx().clone();
        let teclas = ctx.input(|inp| (inp.key_pressed(egui::Key::ArrowLeft), inp.key_pressed(egui::Key::ArrowRight), inp.key_pressed(egui::Key::F)));
        let escribiendo = ctx.egui_wants_keyboard_input();
        if !escribiendo {
            if teclas.0 && let Some(d) = pos.and_then(|p| p.checked_sub(1)) {
                ir = Some(self.filtrado[d]);
            }
            if teclas.1 && let Some(d) = pos.map(|p| p + 1).filter(|&p| p < self.filtrado.len()) {
                ir = Some(self.filtrado[d]);
            }
            if teclas.2 {
                fav = true;
            }
        }
        if fav {
            self.alternar_favorito(&e.ruta);
        }
        if mostrar {
            self.mostrar_en_explorador(&e.ruta);
        }
        if abrir {
            self.abrir_archivo(&e.ruta);
        }
        if copiar {
            ctx.copy_text(e.ruta.display().to_string());
            self.aviso.ok(self.t("Path copied", "Ruta copiada"));
        }
        if let Some(d) = ir {
            self.detalle = Some(d);
        }
        if convertir {
            self.seleccion.insert(e.ruta);
        }
        if cerrar || convertir {
            self.detalle = None;
        }
    }

    fn vacio(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let hover = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let p = Paleta::actual(&ctx);
        let r = ui.available_rect_before_wrap().shrink(6.0);
        if hover {
            ui.painter().rect_stroke(r, CornerRadius::same(32), Stroke::new(3.0, p.gota), egui::StrokeKind::Inside);
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(r.shrink(12.0)), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.14).max(8.0));
                // dos gotas que se juntan: elegir, agrupar y convertir son el mismo gesto
                let (g, _) = ui.allocate_exact_size(vec2(220.0, 112.0), Sense::hover());
                let fase = if comun::menos_movimiento() {
                    0.6
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(33));
                    let t = (ctx.input(|i| i.time) / 4.0).fract() as f32;
                    let ida = 1.0 - (2.0 * t - 1.0).abs();
                    ida * ida * (3.0 - 2.0 * ida)
                };
                let a = pos2(g.left() + 66.0, g.center().y + 4.0);
                gotas::pintar(ui.painter(), a, 52.0, a + vec2(132.0 - 66.0 * fase, -26.0 + 12.0 * fase), 22.0, p.texto);
                ui.add_space(22.0);
                ui.label(RichText::new(self.idioma.t("Gathered and ready", "Todo se junta y sale listo")).font(FontId::new(30.0, FontFamily::Name(comun::FAMILIA_SEMI.into()))));
                ui.add_space(4.0);
                ui.label(RichText::new(self.idioma.t("Add a folder with images or videos, or drop it here. Nothing leaves this computer.", "Añade una carpeta con imágenes o vídeos, o suéltala aquí. Nada sale de este equipo.")).color(p.texto2));
                ui.add_space(14.0);
                if comun::boton_primario(ui, self.idioma.t("Add a folder…", "Añadir una carpeta…")).clicked() {
                    self.pedir_carpeta(&ctx);
                }
                if ui.button(self.idioma.t("Choose images to convert…", "Elegir imágenes para convertir…")).on_hover_text("Ctrl+O").clicked() {
                    self.pedir_imagenes(&ctx);
                }
            });
        });
    }

    fn atajos(&mut self, ctx: &egui::Context) {
        let (buscar, esc) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::F), i.key_pressed(egui::Key::Escape)));
        if buscar {
            self.detalle = None;
            ctx.memory_mut(|m| m.request_focus(self.id_buscar));
        }
        if esc {
            if self.detalle.is_some() {
                self.detalle = None;
            } else if self.opciones {
                self.opciones = false;
            } else if !self.filtro.texto.is_empty() {
                self.filtro.texto.clear();
                self.refiltrar = true;
            } else {
                self.quitar_seleccion();
            }
        }
        let (imagenes, convertir, todas) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::O), i.modifiers.command && i.key_pressed(egui::Key::Enter), i.modifiers.command && i.key_pressed(egui::Key::A)));
        if imagenes {
            self.pedir_imagenes(ctx);
        }
        if convertir && self.detalle.is_none() {
            self.convertir(ctx, self.seleccion.iter().cloned().collect());
        }
        if todas && self.detalle.is_none() && !ctx.egui_wants_keyboard_input() {
            self.seleccionar_visto();
        }
        let soltadas: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        let (carpetas, archivos): (Vec<_>, Vec<_>) = soltadas.into_iter().partition(|s| s.is_dir());
        for d in carpetas {
            self.agregar_carpeta(ctx, d);
        }
        self.agregar_imagenes(ctx, archivos);
    }
}

fn recortar(pintor: &egui::Painter, texto: String, f: FontId, c: Color32, ancho: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(texto, f, c);
    job.wrap = egui::text::TextWrapping { max_width: ancho.max(8.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    pintor.layout_job(job)
}

fn trabajador(cola: Cola, tx: Sender<(u64, Option<egui::ColorImage>)>, cache: PathBuf, ctx: egui::Context) {
    loop {
        let pet = {
            let (m, cv) = &*cola;
            let Ok(mut q) = m.lock() else { return };
            while q.is_empty() {
                q = match cv.wait(q) {
                    Ok(q) => q,
                    Err(_) => return,
                };
            }
            q.pop()
        };
        let Some(p) = pet else { continue };
        let img = logica::miniatura(&p.ruta, p.clave, &cache).ok().map(|m| egui::ColorImage::from_rgba_unmultiplied([m.width() as usize, m.height() as usize], m.as_raw()));
        if tx.send((p.clave, img)).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sondear(&ctx);
        self.atajos(&ctx);
        self.barra_superior(ui);
        self.pie(ui);
        if self.datos.carpetas.is_empty() && self.todas.is_empty() {
            egui::CentralPanel::default().show(ui, |ui| self.vacio(ui));
        } else {
            let ancho = ctx.content_rect().width();
            if self.detalle.is_none() {
                let opciones = (self.opciones && !self.seleccion.is_empty()) || !self.errores.is_empty();
                if !opciones || ancho >= 820.0 {
                    self.lateral(ui);
                }
                if opciones {
                    self.panel_convertir(ui);
                } else if ancho >= 1000.0 {
                    self.panel_detalle(ui);
                }
            }
            let r = egui::CentralPanel::default().show(ui, |ui| match self.detalle.filter(|&i| i < self.todas.len()) {
                Some(i) => self.vista_ampliada(ui, i),
                None => self.rejilla(ui),
            });
            if self.detalle.is_none() {
                self.barra_gotas(&ctx, r.response.rect);
            }
        }
        if self.sucio {
            self.guardar();
        }
    }
}

fn main() -> eframe::Result {
    comun::ejecutar(MARCA, App::new)
}

//! Lógica pura de la galería (sin egui): tipos, escaneo, filtros, etiquetas y miniaturas en caché.

use image::{DynamicImage, ImageDecoder, ImageReader};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Tipo {
    Imagen,
    Video,
    Otro,
}

pub const IMAGENES: [&str; 11] = ["jpg", "jpeg", "jfif", "png", "webp", "gif", "bmp", "ico", "tif", "tiff", "svg"];
const VIDEOS: [&str; 8] = ["mp4", "mov", "mkv", "avi", "webm", "m4v", "wmv", "flv"];

/// Formatos que `image` sabe decodificar (svg cuenta como imagen pero solo se muestra con icono).
pub fn decodificable(p: &Path) -> bool {
    ext(p).is_some_and(|e| IMAGENES.contains(&e.as_str()) && e != "svg")
}

fn ext(p: &Path) -> Option<String> {
    p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase())
}

pub fn tipo_de(p: &Path) -> Tipo {
    match ext(p) {
        Some(e) if IMAGENES.contains(&e.as_str()) => Tipo::Imagen,
        Some(e) if VIDEOS.contains(&e.as_str()) => Tipo::Video,
        _ => Tipo::Otro,
    }
}

#[derive(Clone, Debug)]
pub struct Entrada {
    pub ruta: PathBuf,
    pub nombre: String,
    /// Nombre en minúsculas, para buscar sin recalcular.
    pub busca: String,
    pub tipo: Tipo,
    pub bytes: u64,
    pub fecha: u64,
    /// Hash de ruta + fecha + tamaño: nombre del archivo de miniatura y clave de textura.
    pub clave: u64,
}

pub fn clave_de(ruta: &Path, fecha: u64, bytes: u64) -> u64 {
    // FNV-1a: estable entre ejecuciones (DefaultHasher no lo garantiza).
    struct Fnv(u64);
    impl Hasher for Fnv {
        fn finish(&self) -> u64 {
            self.0
        }
        fn write(&mut self, b: &[u8]) {
            for x in b {
                self.0 = (self.0 ^ *x as u64).wrapping_mul(0x100000001b3);
            }
        }
    }
    let mut h = Fnv(0xcbf29ce484222325);
    ruta.to_string_lossy().hash(&mut h);
    fecha.hash(&mut h);
    bytes.hash(&mut h);
    h.finish()
}

pub fn entrada_de(ruta: PathBuf) -> Entrada {
    let meta = std::fs::metadata(&ruta).ok();
    let bytes = meta.as_ref().map_or(0, |m| m.len());
    let fecha = meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let nombre = ruta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Entrada { tipo: tipo_de(&ruta), busca: nombre.to_lowercase(), clave: clave_de(&ruta, fecha, bytes), nombre, bytes, fecha, ruta }
}

/// Recorre las carpetas y envía los archivos por lotes; se detiene si `seguir` devuelve false.
pub fn escanear(carpetas: &[PathBuf], mut enviar: impl FnMut(Vec<Entrada>) -> bool) {
    let mut lote = Vec::with_capacity(256);
    for c in carpetas {
        for e in walkdir::WalkDir::new(c).into_iter().filter_map(|e| e.ok()).filter(|e| e.file_type().is_file()) {
            let nombre = e.file_name().to_string_lossy();
            if nombre.starts_with('.') || nombre.eq_ignore_ascii_case("thumbs.db") || nombre.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            lote.push(entrada_de(e.into_path()));
            if lote.len() >= 256 && !enviar(std::mem::take(&mut lote)) {
                return;
            }
        }
    }
    if !lote.is_empty() {
        enviar(lote);
    }
}

/// Suma a la biblioteca los archivos recién creados que caen en sus carpetas, sin repetir los que ya están.
pub fn anexar(todas: &mut Vec<Entrada>, carpetas: &[PathBuf], nuevas: Vec<PathBuf>) {
    let mut ya: HashSet<PathBuf> = todas.iter().map(|e| e.ruta.clone()).collect();
    todas.extend(nuevas.into_iter().filter(|n| carpetas.iter().any(|c| n.starts_with(c)) && ya.insert(n.clone())).map(entrada_de));
}

/// Mampostería justificada: (desde, hasta, alto) de cada fila. La última no se estira.
pub fn filas(razones: &[f32], ancho: f32, alto: f32, hueco: f32) -> Vec<(usize, usize, f32)> {
    let mut v = vec![];
    let (mut desde, mut suma) = (0, 0.0);
    for (i, r) in razones.iter().enumerate() {
        suma += r;
        let libre = ancho - hueco * (i - desde) as f32;
        if suma * alto >= libre {
            v.push((desde, i + 1, libre / suma));
            (desde, suma) = (i + 1, 0.0);
        }
    }
    if desde < razones.len() {
        v.push((desde, razones.len(), alto));
    }
    v
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Orden {
    #[default]
    Reciente,
    Nombre,
    Tamano,
}

#[derive(Clone, Default, Debug)]
pub struct Filtro {
    pub tipo: Option<Tipo>,
    pub solo_favoritos: bool,
    pub etiqueta: Option<String>,
    pub texto: String,
    pub orden: Orden,
}

pub fn clave_ruta(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// Índices de `todas` que cumplen el filtro, ya ordenados.
pub fn filtrar(todas: &[Entrada], f: &Filtro, favoritos: &BTreeSet<String>, etiquetas: &BTreeMap<String, Vec<String>>) -> Vec<usize> {
    let palabras: Vec<String> = f.texto.to_lowercase().split_whitespace().map(String::from).collect();
    let mut v: Vec<usize> = todas
        .iter()
        .enumerate()
        .filter(|(_, e)| f.tipo.is_none_or(|t| t == e.tipo))
        .filter(|(_, e)| !f.solo_favoritos || favoritos.contains(&clave_ruta(&e.ruta)))
        .filter(|(_, e)| f.etiqueta.as_ref().is_none_or(|t| etiquetas.get(&clave_ruta(&e.ruta)).is_some_and(|l| l.contains(t))))
        .filter(|(_, e)| palabras.iter().all(|p| e.busca.contains(p.as_str())))
        .map(|(i, _)| i)
        .collect();
    match f.orden {
        Orden::Reciente => v.sort_by(|&a, &b| todas[b].fecha.cmp(&todas[a].fecha).then(todas[a].busca.cmp(&todas[b].busca))),
        Orden::Nombre => v.sort_by(|&a, &b| todas[a].busca.cmp(&todas[b].busca)),
        Orden::Tamano => v.sort_by(|&a, &b| todas[b].bytes.cmp(&todas[a].bytes).then(todas[a].busca.cmp(&todas[b].busca))),
    }
    v
}

/// Etiqueta normalizada: sin espacios sobrantes ni «#», en minúsculas. None si queda vacía.
pub fn normalizar_etiqueta(t: &str) -> Option<String> {
    let t = t.trim().trim_start_matches('#').trim().to_lowercase();
    (!t.is_empty()).then_some(t)
}

/// Etiquetas existentes con su número de archivos, de más a menos usadas.
pub fn contar_etiquetas(etiquetas: &BTreeMap<String, Vec<String>>) -> Vec<(String, usize)> {
    let mut m: BTreeMap<&str, usize> = BTreeMap::new();
    for l in etiquetas.values() {
        for t in l {
            *m.entry(t).or_default() += 1;
        }
    }
    let mut v: Vec<(String, usize)> = m.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// Abre respetando la orientación EXIF.
pub fn abrir(p: &Path) -> Result<DynamicImage, String> {
    let mut dec = ImageReader::open(p).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?.into_decoder().map_err(|e| e.to_string())?;
    let o = dec.orientation().map_err(|e| e.to_string())?;
    let mut img = DynamicImage::from_decoder(dec).map_err(|e| e.to_string())?;
    img.apply_orientation(o);
    Ok(img)
}

pub const LADO_MINIATURA: u32 = 320;

/// Miniatura RGBA: la lee del caché en disco o la genera y la guarda (JPEG, calidad 82).
pub fn miniatura(origen: &Path, clave: u64, cache: &Path) -> Result<image::RgbaImage, String> {
    let archivo = cache.join(format!("{clave:016x}.jpg"));
    if let Ok(img) = image::open(&archivo) {
        return Ok(img.to_rgba8());
    }
    let t = abrir(origen)?.thumbnail(LADO_MINIATURA, LADO_MINIATURA);
    let rgb = DynamicImage::ImageRgb8(flatten(&t));
    let _ = std::fs::create_dir_all(cache);
    let tmp = archivo.with_extension("tmp");
    // el caché es opcional: si no se puede escribir, la miniatura se muestra igual
    if let Ok(f) = std::fs::File::create(&tmp) {
        let ok = rgb.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 82)).is_ok();
        if ok {
            let _ = std::fs::rename(&tmp, &archivo);
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Ok(t.to_rgba8())
}

/// Transparencia sobre gris medio para poder guardar en JPEG.
fn flatten(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    let mut out = image::RgbImage::new(rgba.width(), rgba.height());
    for (o, p) in out.pixels_mut().zip(rgba.pixels()) {
        let a = p[3] as u32;
        let m = |c: u8| ((c as u32 * a + 128 * (255 - a) + 127) / 255) as u8;
        *o = image::Rgb([m(p[0]), m(p[1]), m(p[2])]);
    }
    out
}

pub fn tamano_legible(b: u64) -> String {
    match b {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / (1u64 << 30) as f64),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / 1048576.0),
        b => format!("{} KB", (b / 1024).max(1)),
    }
}

/// Fecha civil (AAAA-MM-DD, UTC) desde segundos Unix, sin depender de chrono.
pub fn fecha_legible(secs: u64) -> String {
    let z = (secs / 86400) as i64 + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("azogue-prueba-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn e(nombre: &str, tipo: Tipo, bytes: u64, fecha: u64) -> Entrada {
        let ruta = PathBuf::from(format!("/x/{nombre}"));
        Entrada { busca: nombre.to_lowercase(), nombre: nombre.into(), tipo, bytes, fecha, clave: clave_de(&ruta, fecha, bytes), ruta }
    }

    #[test]
    fn tipos() {
        assert_eq!(tipo_de(Path::new("a.JPG")), Tipo::Imagen);
        assert_eq!(tipo_de(Path::new("a.mp4")), Tipo::Video);
        assert_eq!(tipo_de(Path::new("a.psd")), Tipo::Otro);
        assert_eq!(tipo_de(Path::new("sin_extension")), Tipo::Otro);
    }

    #[test]
    fn filtros_busqueda_favoritos_y_etiquetas() {
        let t = vec![e("Playa_azul.png", Tipo::Imagen, 10, 3), e("clip.mp4", Tipo::Video, 99, 2), e("playa.txt", Tipo::Otro, 1, 1)];
        let fav: BTreeSet<String> = [clave_ruta(&t[1].ruta)].into();
        let mut et = BTreeMap::new();
        et.insert(clave_ruta(&t[0].ruta), vec!["verano".to_string()]);
        let mut f = Filtro::default();
        assert_eq!(filtrar(&t, &f, &fav, &et), vec![0, 1, 2], "reciente primero");
        f.texto = "PLAYA".into();
        assert_eq!(filtrar(&t, &f, &fav, &et), vec![0, 2]);
        f.tipo = Some(Tipo::Imagen);
        assert_eq!(filtrar(&t, &f, &fav, &et), vec![0]);
        f = Filtro { solo_favoritos: true, ..Default::default() };
        assert_eq!(filtrar(&t, &f, &fav, &et), vec![1]);
        f = Filtro { etiqueta: Some("verano".into()), ..Default::default() };
        assert_eq!(filtrar(&t, &f, &fav, &et), vec![0]);
        f = Filtro { orden: Orden::Tamano, ..Default::default() };
        assert_eq!(filtrar(&t, &f, &fav, &et), vec![1, 0, 2]);
        f = Filtro { texto: "no existe".into(), ..Default::default() };
        assert!(filtrar(&t, &f, &fav, &et).is_empty());
    }

    #[test]
    fn etiquetas() {
        assert_eq!(normalizar_etiqueta("  #Logo "), Some("logo".into()));
        assert_eq!(normalizar_etiqueta(" # "), None);
        let mut m = BTreeMap::new();
        m.insert("a".to_string(), vec!["x".to_string(), "y".to_string()]);
        m.insert("b".to_string(), vec!["y".to_string()]);
        assert_eq!(contar_etiquetas(&m), vec![("y".into(), 2), ("x".into(), 1)]);
    }

    #[test]
    fn escaneo_recursivo_y_miniatura_en_cache() {
        let d = carpeta("esc");
        std::fs::create_dir_all(d.join("sub")).unwrap();
        image::RgbaImage::from_pixel(800, 400, image::Rgba([10, 200, 30, 255])).save(d.join("sub/a.png")).unwrap();
        std::fs::write(d.join("nota.txt"), "x").unwrap();
        std::fs::write(d.join(".oculto.png"), "x").unwrap();
        let mut v = vec![];
        escanear(std::slice::from_ref(&d), |l| {
            v.extend(l);
            true
        });
        assert_eq!(v.len(), 2);
        let img = v.iter().find(|x| x.tipo == Tipo::Imagen).unwrap();
        let cache = d.join("cache");
        let m = miniatura(&img.ruta, img.clave, &cache).unwrap();
        assert_eq!((m.width(), m.height()), (320, 160));
        assert!(cache.join(format!("{:016x}.jpg", img.clave)).exists());
        // segunda lectura sale del caché aunque el original ya no exista
        std::fs::remove_file(&img.ruta).unwrap();
        assert_eq!(miniatura(&img.ruta, img.clave, &cache).unwrap().width(), 320);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn archivo_roto_da_error_y_fechas() {
        let d = carpeta("roto");
        let p = d.join("x.png");
        std::fs::write(&p, "no").unwrap();
        assert!(miniatura(&p, 1, &d.join("c")).is_err());
        assert_eq!(fecha_legible(0), "1970-01-01");
        assert_eq!(fecha_legible(1_700_000_000), "2023-11-14");
        assert_eq!(tamano_legible(1536 * 1024), "1.5 MB");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn anexar_solo_lo_nuevo_de_la_biblioteca() {
        let mut t = vec![e("a.png", Tipo::Imagen, 1, 1)];
        let n = |s: &str| PathBuf::from(s);
        anexar(&mut t, &[n("/x")], vec![n("/x/a.png"), n("/x/a.webp"), n("/x/a.webp"), n("/fuera/a.webp")]);
        assert_eq!(t.iter().map(|e| e.nombre.as_str()).collect::<Vec<_>>(), ["a.png", "a.webp"]);
    }

    #[test]
    fn filas_llenan_el_ancho() {
        let f = filas(&[1.5, 1.0, 0.5, 2.0, 1.0], 600.0, 200.0, 4.0);
        assert_eq!(f.iter().map(|f| (f.0, f.1)).collect::<Vec<_>>(), [(0, 3), (3, 5)]);
        let (desde, hasta, h) = f[0];
        assert!((h * 3.0 + 4.0 * (hasta - desde - 1) as f32 - 600.0).abs() < 0.01);
        assert!(h <= 200.0);
        assert_eq!(filas(&[1.0], 600.0, 200.0, 4.0), [(0, 1, 200.0)]);
        assert!(filas(&[], 600.0, 200.0, 4.0).is_empty());
    }

    #[test]
    fn clave_estable() {
        assert_eq!(clave_de(Path::new("a"), 1, 2), clave_de(Path::new("a"), 1, 2));
        assert_ne!(clave_de(Path::new("a"), 1, 2), clave_de(Path::new("a"), 2, 2));
    }
}

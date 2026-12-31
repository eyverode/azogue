//! Lógica pura de conversión (sin egui, viene de Muda): formatos, tamaño, nombres libres, escritura y lotes.

use image::codecs::{gif::GifEncoder, ico::IcoEncoder, jpeg::JpegEncoder, png, tiff::TiffEncoder, webp::WebPEncoder};
use crate::logica::abrir;
use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbImage};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Formato {
    Jpg,
    Png,
    Webp,
    Tiff,
    Bmp,
    Gif,
    Ico,
    Pdf,
}

impl Formato {
    pub const TODOS: [Formato; 8] = [Self::Jpg, Self::Png, Self::Webp, Self::Tiff, Self::Bmp, Self::Gif, Self::Ico, Self::Pdf];

    pub fn ext(self) -> &'static str {
        match self {
            Self::Jpg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Tiff => "tiff",
            Self::Bmp => "bmp",
            Self::Gif => "gif",
            Self::Ico => "ico",
            Self::Pdf => "pdf",
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Jpg => "JPG",
            Self::Png => "PNG",
            Self::Webp => "WEBP",
            Self::Tiff => "TIFF",
            Self::Bmp => "BMP",
            Self::Gif => "GIF",
            Self::Ico => "ICO",
            Self::Pdf => "PDF",
        }
    }

    /// Formatos sin transparencia: se aplana sobre blanco.
    pub fn sin_alfa(self) -> bool {
        matches!(self, Self::Jpg | Self::Bmp | Self::Pdf)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Tam {
    Original,
    /// Cabe dentro de ancho × alto manteniendo proporción (nunca agranda).
    Caber { w: u32, h: u32 },
    Porcentaje(u32),
}

#[derive(Clone, Debug)]
pub struct Opciones {
    pub formato: Formato,
    pub calidad: u8,
    pub tam: Tam,
    /// None = junto al original.
    pub carpeta: Option<PathBuf>,
}

/// Tamaño final según el modo. Mínimo 1 px; en ICO se limita a 256.
pub fn tam_destino(w: u32, h: u32, tam: Tam, formato: Formato) -> (u32, u32) {
    let (mut nw, mut nh) = match tam {
        Tam::Original => (w, h),
        Tam::Porcentaje(p) => {
            let f = p.clamp(1, 1000) as f64 / 100.0;
            ((w as f64 * f).round() as u32, (h as f64 * f).round() as u32)
        }
        Tam::Caber { w: mw, h: mh } => {
            let f = (mw.max(1) as f64 / w as f64).min(mh.max(1) as f64 / h as f64).min(1.0);
            ((w as f64 * f).round() as u32, (h as f64 * f).round() as u32)
        }
    };
    if formato == Formato::Ico && (nw > 256 || nh > 256) {
        let f = 256.0 / nw.max(nh) as f64;
        nw = (nw as f64 * f).round() as u32;
        nh = (nh as f64 * f).round() as u32;
    }
    (nw.max(1), nh.max(1))
}

/// Crea `base` o `base (1)`, `base (2)`… sin pisar nada (create_new: ni siquiera ante una carrera).
fn abrir_libre(base: &Path) -> std::io::Result<(std::fs::File, PathBuf)> {
    let stem = base.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = base.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    for n in 0..10_000u32 {
        let ruta = if n == 0 { base.to_path_buf() } else { base.with_file_name(format!("{stem} ({n}){ext}")) };
        match OpenOptions::new().write(true).create_new(true).open(&ruta) {
            Ok(f) => return Ok((f, ruta)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("no free file name"))
}

fn aplanar(img: &DynamicImage) -> RgbImage {
    let rgba = img.to_rgba8();
    let mut out = RgbImage::new(rgba.width(), rgba.height());
    for (o, p) in out.pixels_mut().zip(rgba.pixels()) {
        let a = p[3] as u32;
        let m = |c: u8| ((c as u32 * a + 255 * (255 - a) + 127) / 255) as u8;
        *o = image::Rgb([m(p[0]), m(p[1]), m(p[2])]);
    }
    out
}

/// PDF de una página con el JPG incrustado (DCTDecode), a 300 ppp.
pub fn pdf_con_jpeg(jpeg: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (pw, ph) = (w as f64 * 72.0 / 300.0, h as f64 * 72.0 / 300.0);
    let contenido = format!("q {pw:.2} 0 0 {ph:.2} 0 0 cm /Im0 Do Q");
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut pos = Vec::new();
    let mut obj = |out: &mut Vec<u8>, cuerpo: &[u8]| {
        pos.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", pos.len()).as_bytes());
        out.extend_from_slice(cuerpo);
        out.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
    obj(&mut out, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    obj(&mut out, format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pw:.2} {ph:.2}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>").as_bytes());
    let mut im = format!("<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n", jpeg.len()).into_bytes();
    im.extend_from_slice(jpeg);
    im.extend_from_slice(b"\nendstream");
    obj(&mut out, &im);
    obj(&mut out, format!("<< /Length {} >>\nstream\n{contenido}\nendstream", contenido.len()).as_bytes());
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", pos.len() + 1).as_bytes());
    for p in &pos {
        out.extend_from_slice(format!("{p:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", pos.len() + 1).as_bytes());
    out
}

/// Codifica ya redimensionada en memoria.
pub fn codificar(img: &DynamicImage, o: &Opciones) -> Result<Vec<u8>, String> {
    let e = |x: image::ImageError| x.to_string();
    let (w, h) = (img.width(), img.height());
    let mut buf = Vec::new();
    match o.formato {
        Formato::Jpg | Formato::Pdf => {
            let rgb = aplanar(img);
            let mut jpg = Vec::new();
            JpegEncoder::new_with_quality(&mut jpg, o.calidad.clamp(1, 100)).write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8).map_err(e)?;
            buf = if o.formato == Formato::Pdf { pdf_con_jpeg(&jpg, w, h) } else { jpg };
        }
        Formato::Bmp => {
            let rgb = aplanar(img);
            image::codecs::bmp::BmpEncoder::new(&mut buf).write_image(rgb.as_raw(), w, h, ExtendedColorType::Rgb8).map_err(e)?;
        }
        Formato::Png | Formato::Tiff => {
            // Se conserva gris y 16 bits; el resto pasa a 8 bits con o sin alfa.
            let n = match img {
                DynamicImage::ImageLuma8(_) | DynamicImage::ImageLumaA8(_) | DynamicImage::ImageRgb8(_) | DynamicImage::ImageRgba8(_) | DynamicImage::ImageLuma16(_) | DynamicImage::ImageLumaA16(_) | DynamicImage::ImageRgb16(_) | DynamicImage::ImageRgba16(_) => img.clone(),
                _ if img.color().has_alpha() => DynamicImage::ImageRgba8(img.to_rgba8()),
                _ => DynamicImage::ImageRgb8(img.to_rgb8()),
            };
            if o.formato == Formato::Png {
                png::PngEncoder::new_with_quality(&mut buf, png::CompressionType::Best, png::FilterType::Adaptive).write_image(n.as_bytes(), w, h, n.color().into()).map_err(e)?;
            } else {
                TiffEncoder::new(Cursor::new(&mut buf)).write_image(n.as_bytes(), w, h, n.color().into()).map_err(e)?;
            }
        }
        Formato::Webp => {
            WebPEncoder::new_lossless(&mut buf).write_image(img.to_rgba8().as_raw(), w, h, ExtendedColorType::Rgba8).map_err(e)?;
        }
        Formato::Gif => {
            GifEncoder::new_with_speed(&mut buf, 3).encode(img.to_rgba8().as_raw(), w, h, ExtendedColorType::Rgba8).map_err(e)?;
        }
        Formato::Ico => {
            IcoEncoder::new(&mut buf).write_image(img.to_rgba8().as_raw(), w, h, ExtendedColorType::Rgba8).map_err(e)?;
        }
    }
    Ok(buf)
}

/// Convierte un archivo. Devuelve (ruta de salida, bytes). Nunca sobrescribe.
pub fn convertir(src: &Path, o: &Opciones) -> Result<(PathBuf, u64), String> {
    let mut img = abrir(src)?;
    let (nw, nh) = tam_destino(img.width(), img.height(), o.tam, o.formato);
    if (nw, nh) != (img.width(), img.height()) {
        img = img.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3);
    }
    let datos = codificar(&img, o)?;
    let dir = o.carpeta.clone().or_else(|| src.parent().map(Path::to_path_buf)).unwrap_or_default();
    if !dir.as_os_str().is_empty() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    let base = dir.join(format!("{}.{}", src.file_stem().map(|s| s.to_string_lossy()).unwrap_or_default(), o.formato.ext()));
    let (mut f, ruta) = abrir_libre(&base).map_err(|e| e.to_string())?;
    if let Err(e) = f.write_all(&datos) {
        drop(f);
        let _ = std::fs::remove_file(&ruta); // no deja un archivo a medias
        return Err(e.to_string());
    }
    Ok((ruta, datos.len() as u64))
}

/// Convierte por orden y avisa de cada una; al cancelar se detiene entre dos imágenes y conserva lo ya hecho.
pub fn lote(rutas: Vec<PathBuf>, o: &Opciones, cancelar: &AtomicBool, mut avisar: impl FnMut(PathBuf, Result<(PathBuf, u64), String>)) {
    for r in rutas {
        if cancelar.load(Ordering::SeqCst) {
            return;
        }
        let res = convertir(&r, o);
        avisar(r, res);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("convertir-prueba-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn muestra(dir: &Path) -> PathBuf {
        let p = dir.join("t.png");
        let mut im = image::RgbaImage::new(40, 20);
        for px in im.pixels_mut() {
            *px = image::Rgba([255, 0, 0, 128]);
        }
        im.save(&p).unwrap();
        p
    }

    fn opc(f: Formato) -> Opciones {
        Opciones { formato: f, calidad: 90, tam: Tam::Original, carpeta: None }
    }

    #[test]
    fn cada_formato_se_escribe_y_se_vuelve_a_leer() {
        let d = carpeta("todos");
        let src = muestra(&d);
        for f in Formato::TODOS {
            let (out, n) = convertir(&src, &opc(f)).unwrap();
            assert!(n > 0 && out.exists(), "{f:?}");
            if f != Formato::Pdf {
                let im = image::open(&out).unwrap();
                assert_eq!((im.width(), im.height()), (40, 20), "{f:?}");
            } else {
                let b = std::fs::read(&out).unwrap();
                assert!(b.starts_with(b"%PDF-") && b.ends_with(b"%%EOF\n"));
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn nunca_sobrescribe() {
        let d = carpeta("libre");
        let src = muestra(&d);
        let a = convertir(&src, &opc(Formato::Png)).unwrap().0;
        let b = convertir(&src, &opc(Formato::Png)).unwrap().0;
        assert_eq!(a.file_name().unwrap(), "t (1).png");
        assert_eq!(b.file_name().unwrap(), "t (2).png");
        assert!(src.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn alfa_se_aplana_sobre_blanco_y_webp_es_sin_perdida() {
        let d = carpeta("alfa");
        let src = muestra(&d);
        let jpg = image::open(convertir(&src, &opc(Formato::Jpg)).unwrap().0).unwrap().to_rgb8();
        assert!(jpg.get_pixel(5, 5)[1] > 100, "el fondo debe ser claro, no negro");
        let w = image::open(convertir(&src, &opc(Formato::Webp)).unwrap().0).unwrap().to_rgba8();
        assert_eq!(w.get_pixel(0, 0).0, [255, 0, 0, 128]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn carpeta_de_salida_y_redimension() {
        let d = carpeta("salida");
        let src = muestra(&d);
        let o = Opciones { formato: Formato::Jpg, calidad: 80, tam: Tam::Porcentaje(50), carpeta: Some(d.join("sub/x")) };
        let (out, _) = convertir(&src, &o).unwrap();
        assert!(out.starts_with(d.join("sub/x")));
        let im = image::open(&out).unwrap();
        assert_eq!((im.width(), im.height()), (20, 10));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn tamanos() {
        assert_eq!(tam_destino(4000, 2000, Tam::Caber { w: 1000, h: 1000 }, Formato::Jpg), (1000, 500));
        assert_eq!(tam_destino(100, 50, Tam::Caber { w: 1000, h: 1000 }, Formato::Jpg), (100, 50), "no agranda");
        assert_eq!(tam_destino(1000, 500, Tam::Porcentaje(25), Formato::Png), (250, 125));
        assert_eq!(tam_destino(1000, 500, Tam::Original, Formato::Ico), (256, 128));
        assert_eq!(tam_destino(1, 1, Tam::Porcentaje(1), Formato::Png), (1, 1));
    }

    #[test]
    fn archivo_roto_da_error_sin_dejar_salida() {
        let d = carpeta("roto");
        let src = d.join("mala.png");
        std::fs::write(&src, b"no soy una imagen").unwrap();
        assert!(convertir(&src, &opc(Formato::Jpg)).is_err());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lote_sigue_tras_un_error_y_se_cancela_sin_perder_lo_hecho() {
        let d = carpeta("lote");
        let src = muestra(&d);
        let mala = d.join("mala.png");
        std::fs::write(&mala, b"no").unwrap();
        let cancelar = AtomicBool::new(false);
        let mut v = vec![];
        lote(vec![mala.clone(), src.clone()], &opc(Formato::Webp), &cancelar, |r, x| v.push((r, x.is_ok())));
        assert_eq!(v, vec![(mala, false), (src.clone(), true)]);
        let mut n = 0;
        lote(vec![src.clone(), src], &opc(Formato::Bmp), &cancelar, |_, x| {
            assert!(x.unwrap().0.exists());
            n += 1;
            cancelar.store(true, Ordering::SeqCst);
        });
        assert_eq!(n, 1);
        let _ = std::fs::remove_dir_all(&d);
    }
}

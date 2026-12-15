//! Las carátulas: se traen, se dejan al tamaño justo en que se ven y se sueltan cuando sobran.
use crate::{ajustes, red};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

/// Cómo se recorta: con esquinas redondeadas (en píxeles) o en círculo.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Forma {
    Esquinas(u16),
    Circulo,
    /// Ancha, para la cabecera de un artista.
    Ancha(u16),
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Clave {
    url: String,
    lado: u16,
    forma: Forma,
}

struct Guardada {
    img: Image,
    bytes: usize,
    uso: u64,
}

type Espera = Box<dyn FnOnce(&Image)>;

#[derive(Default)]
struct Almacen {
    hechas: HashMap<Clave, Guardada>,
    esperan: HashMap<Clave, Vec<Espera>>,
    malas: HashSet<String>,
    bytes: usize,
    uso: u64,
}

/// Lo que ocupan como mucho las carátulas que no se están viendo.
const TOPE: usize = 10 * 1024 * 1024;

thread_local! {
    static ALMACEN: RefCell<Almacen> = RefCell::new(Almacen::default());
    static ESCALA: RefCell<f32> = const { RefCell::new(1.0) };
    static COLORES: RefCell<HashMap<String, u32>> = RefCell::new(HashMap::new());
}

pub fn poner_escala(e: f32) {
    ESCALA.with(|x| *x.borrow_mut() = e.clamp(0.5, 4.0));
}

pub fn escala() -> f32 {
    ESCALA.with(|x| *x.borrow())
}

/// Pide una carátula de [lado] puntos.
pub fn pedir(url: &str, lado: u16, forma: Forma, entregar: impl FnOnce(&Image) + 'static) {
    let px = |n: u16| ((n as f32) * escala()).round() as u16;
    let forma = match forma {
        Forma::Esquinas(r) => Forma::Esquinas(px(r)),
        otra => otra,
    };
    pedir_px(url, px(lado), forma, entregar)
}

/// Pide una carátula de [lado] píxeles justos. Si ya está, se entrega en el acto.
pub fn pedir_px(url: &str, lado: u16, forma: Forma, entregar: impl FnOnce(&Image) + 'static) {
    if url.is_empty() || lado == 0 {
        return;
    }
    let clave = Clave { url: url.into(), lado, forma };
    let lista = ALMACEN.with(|a| {
        let mut a = a.borrow_mut();
        a.uso += 1;
        let uso = a.uso;
        a.hechas.get_mut(&clave).map(|g| {
            g.uso = uso;
            g.img.clone()
        })
    });
    if let Some(i) = lista {
        return entregar(&i);
    }
    let nueva = ALMACEN.with(|a| {
        let mut a = a.borrow_mut();
        if a.malas.contains(url) {
            return false;
        }
        let v = a.esperan.entry(clave.clone()).or_default();
        v.push(Box::new(entregar));
        v.len() == 1
    });
    if !nueva {
        return;
    }
    let c = clave.clone();
    red::lanzar_foto(move || hacer(&c), move |r| llegada(clave, r));
}

fn llegada(clave: Clave, r: Option<(SharedPixelBuffer<Rgba8Pixel>, u32)>) {
    let esperan = ALMACEN.with(|a| a.borrow_mut().esperan.remove(&clave)).unwrap_or_default();
    let Some((b, color)) = r else {
        ALMACEN.with(|a| a.borrow_mut().malas.insert(clave.url));
        return;
    };
    COLORES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 2000 {
            c.clear();
        }
        c.insert(clave.url.clone(), color);
    });
    let bytes = b.as_bytes().len();
    let img = Image::from_rgba8_premultiplied(b);
    ALMACEN.with(|a| {
        let mut a = a.borrow_mut();
        a.uso += 1;
        let uso = a.uso;
        a.bytes += bytes;
        a.hechas.insert(clave, Guardada { img: img.clone(), bytes, uso });
        // Fuera las que hace más que no se usan
        while a.bytes > TOPE && a.hechas.len() > 8 {
            let Some(k) = a.hechas.iter().min_by_key(|x| x.1.uso).map(|x| x.0.clone()) else { break };
            if let Some(g) = a.hechas.remove(&k) {
                a.bytes -= g.bytes;
            }
        }
    });
    for f in esperan {
        f(&img)
    }
}

fn en_disco(url: &str) -> std::path::PathBuf {
    let mut h = DefaultHasher::new();
    url.hash(&mut h);
    ajustes::cache().join("fotos").join(format!("{:016x}", h.finish()))
}

fn bytes_de(url: &str) -> Option<Vec<u8>> {
    let ruta = en_disco(url);
    if let Ok(b) = std::fs::read(&ruta) {
        return Some(b);
    }
    let r = red::traer(url, &[("user-agent", red::NAVEGADOR)]).ok().filter(|r| r.estado == 200)?;
    if let Some(p) = ruta.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(&ruta, &r.cuerpo);
    Some(r.cuerpo)
}

/// Deja en el disco solo las fotos más recientes.
pub fn limpiar_disco() {
    let Ok(l) = std::fs::read_dir(ajustes::cache().join("fotos")) else { return };
    let mut v: Vec<_> = l.flatten().filter_map(|e| e.metadata().ok().map(|m| (m.modified().ok(), m.len(), e.path()))).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    let mut suma = 0;
    for (_, n, p) in v {
        suma += n;
        if suma > 40 * 1024 * 1024 {
            let _ = std::fs::remove_file(p);
        }
    }
}

fn hacer(c: &Clave) -> Option<(SharedPixelBuffer<Rgba8Pixel>, u32)> {
    let b = bytes_de(&c.url)?;
    let img = match image::load_from_memory(&b) {
        Ok(i) => i,
        Err(_) => {
            let _ = std::fs::remove_file(en_disco(&c.url));
            return None;
        }
    };
    let (w, h) = (img.width(), img.height());
    let (tw, th) = match c.forma {
        Forma::Ancha(alto) => (c.lado as u32, alto as u32),
        _ => (c.lado as u32, c.lado as u32),
    };
    if w == 0 || h == 0 || tw == 0 || th == 0 {
        return None;
    }
    // Se recorta lo que sobra y se reduce de una vez
    let (cw, ch) = if w as u64 * th as u64 > h as u64 * tw as u64 { (h * tw / th, h) } else { (w, w * th / tw) };
    let (cw, ch) = (cw.max(1), ch.max(1));
    // En las cabeceras la cara suele estar arriba
    let y = if matches!(c.forma, Forma::Ancha(_)) { (h - ch) / 5 } else { (h - ch) / 2 };
    let recorte = img.crop_imm((w - cw) / 2, y, cw, ch);
    drop(img);
    let filtro = if cw > tw * 2 { image::imageops::FilterType::Triangle } else { image::imageops::FilterType::CatmullRom };
    let mut px = recorte.resize_exact(tw, th, filtro).to_rgba8();
    drop(recorte);
    let color = color_de(&px);
    match c.forma {
        Forma::Esquinas(r) => redondear(&mut px, r as f32),
        Forma::Circulo => redondear(&mut px, tw as f32 / 2.0),
        Forma::Ancha(_) => {}
    }
    let mut s = SharedPixelBuffer::<Rgba8Pixel>::new(tw, th);
    s.make_mut_bytes().copy_from_slice(px.as_raw());
    Some((s, color))
}

/// Bordes suaves, con el color ya multiplicado por la transparencia.
fn redondear(px: &mut image::RgbaImage, r: f32) {
    let (w, h) = (px.width() as f32, px.height() as f32);
    let r = r.min(w / 2.0).min(h / 2.0);
    for (x, y, p) in px.enumerate_pixels_mut() {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let dx = (r - fx).max(fx - (w - r)).max(0.0);
        let dy = (r - fy).max(fy - (h - r)).max(0.0);
        let a = if dx > 0.0 && dy > 0.0 || r * 2.0 >= w { (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0) } else { 1.0 };
        let a = a * p.0[3] as f32 / 255.0;
        if a < 1.0 {
            for c in &mut p.0[..3] {
                *c = (*c as f32 * a) as u8;
            }
            p.0[3] = (a * 255.0) as u8;
        }
    }
}

// ── El color de una carátula ────────────────────────────────────────────────

fn lineal(v: f32) -> f32 {
    let x = v / 255.0;
    if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

/// Bajado lo justo para que el texto blanco se lea encima (4,5 a 1).
pub fn ajustar(hex: u32) -> u32 {
    let mut c = [(hex >> 16 & 255) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32];
    while 0.2126 * lineal(c[0]) + 0.7152 * lineal(c[1]) + 0.0722 * lineal(c[2]) > 0.17 {
        c = c.map(|x| x * 0.94);
    }
    let max = c.iter().fold(0f32, |a, b| a.max(*b));
    if max < 40.0 {
        let k = 46.0 / max.max(12.0);
        c = c.map(|x| (x * k + 8.0).min(70.0));
    }
    (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}

fn color_de(px: &image::RgbaImage) -> u32 {
    // Se reparten los píxeles en 24 tonos y gana el que más pesa, contando más los vivos
    let mut tonos = [[0f32; 4]; 25];
    let paso = ((px.width() * px.height()) as usize / 1600).max(1);
    for p in px.pixels().step_by(paso) {
        let [r, g, b, _] = p.0.map(|x| x as f32);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let d = max - min;
        let s = if max > 0.0 { d / max } else { 0.0 };
        let v = max / 255.0;
        let (caja, peso) = if s > 0.18 && v > 0.14 {
            let t = if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
            (((t * 4.0) as usize) % 24, s * s * (0.35 + v))
        } else {
            (24, 0.006 + v * 0.02)
        };
        let c = &mut tonos[caja];
        c[0] += peso;
        c[1] += r * peso;
        c[2] += g * peso;
        c[3] += b * peso;
    }
    let m = tonos.iter().fold([0f32; 4], |a, b| if b[0] > a[0] { *b } else { a });
    if m[0] <= 0.0 {
        return 0x535353;
    }
    ajustar(((m[1] / m[0]) as u32) << 16 | ((m[2] / m[0]) as u32) << 8 | (m[3] / m[0]) as u32)
}

/// El color de una carátula, ahora o cuando llegue.
pub fn color(url: &str, entregar: impl FnOnce(u32) + 'static) {
    if let Some(c) = COLORES.with(|c| c.borrow().get(url).copied()) {
        return entregar(c);
    }
    let u = Rc::new(url.to_string());
    pedir(url, 40, Forma::Esquinas(0), move |_| {
        let c = COLORES.with(|c| c.borrow().get(u.as_str()).copied()).unwrap_or(0x535353);
        entregar(c)
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_texto_blanco_se_lee_encima() {
        for c in [0xffffff, 0xffff00, 0x1ed760, 0x8be9fd, 0x123456] {
            let a = ajustar(c);
            let l = 0.2126 * lineal((a >> 16 & 255) as f32) + 0.7152 * lineal((a >> 8 & 255) as f32) + 0.0722 * lineal((a & 255) as f32);
            assert!(1.05 / (l + 0.05) >= 4.5, "{c:06x} -> {a:06x}");
        }
    }

    #[test]
    fn saca_el_color_vivo() {
        let mut i = image::RgbaImage::from_pixel(40, 40, image::Rgba([128, 128, 128, 255]));
        for x in 0..12 {
            for y in 0..40 {
                i.put_pixel(x, y, image::Rgba([200, 20, 20, 255]));
            }
        }
        let c = color_de(&i);
        assert!((c >> 16) > 100 && (c >> 8 & 255) < 40, "{c:06x}");
    }

    #[test]
    fn el_circulo_deja_las_esquinas_vacias() {
        let mut i = image::RgbaImage::from_pixel(20, 20, image::Rgba([255, 255, 255, 255]));
        redondear(&mut i, 10.0);
        assert_eq!(i.get_pixel(0, 0).0[3], 0);
        assert_eq!(i.get_pixel(10, 10).0[3], 255);
    }
}

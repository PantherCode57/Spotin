//! El que suena. Descarga cada canción a un archivo temporal y la va tocando según llega, así en la
//! memoria solo está el trocito que se oye.
use crate::ajustes;
use crate::red;
use crate::youtube::Audio;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

// ── Descarga ────────────────────────────────────────────────────────────────

struct Estado {
    bajado: u64,
    error: Option<String>,
    parar: bool,
}

pub struct Descarga {
    ruta: PathBuf,
    total: u64,
    estado: Mutex<Estado>,
    cambia: Condvar,
}

const TROZO: u64 = 512 * 1024;

impl Descarga {
    pub fn empezar(a: Audio) -> Result<Arc<Descarga>, String> {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = ajustes::cache().join("sonando");
        std::fs::create_dir_all(&dir).map_err(|e| format!("No se puede escribir en el disco ({e})"))?;
        let ruta = dir.join(format!("{}-{}.m4a", std::process::id(), N.fetch_add(1, Relaxed)));
        let mut f = File::create(&ruta).map_err(|e| format!("No se puede escribir en el disco ({e})"))?;
        let d = Arc::new(Descarga { ruta, total: a.bytes, estado: Mutex::new(Estado { bajado: 0, error: None, parar: false }), cambia: Condvar::new() });
        let mia = d.clone();
        std::thread::Builder::new()
            .name("descarga".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                let mut fallos = 0;
                while mia.estado.lock().unwrap().bajado < mia.total {
                    let desde = mia.estado.lock().unwrap().bajado;
                    if mia.estado.lock().unwrap().parar {
                        break;
                    }
                    match mia.trozo(&a.url, desde, &mut f) {
                        Ok(()) => fallos = 0,
                        Err(e) => {
                            fallos += 1;
                            if fallos > 4 {
                                mia.estado.lock().unwrap().error = Some(e);
                                mia.cambia.notify_all();
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(400 * fallos));
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(d)
    }

    /// Un archivo que ya está en el disco, para las pruebas.
    #[cfg(feature = "prueba")]
    pub fn de_archivo(origen: &str) -> Result<Arc<Descarga>, String> {
        let dir = ajustes::cache().join("sonando");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let ruta = dir.join(format!("prueba-{:?}.m4a", Instant::now()).replace([' ', ':', '{', '}'], ""));
        let total = std::fs::copy(origen, &ruta).map_err(|e| e.to_string())?;
        Ok(Arc::new(Descarga { ruta, total, estado: Mutex::new(Estado { bajado: total, error: None, parar: false }), cambia: Condvar::new() }))
    }

    fn trozo(&self, url: &str, desde: u64, f: &mut File) -> Result<(), String> {
        let hasta = (desde + TROZO).min(self.total) - 1;
        let r = red::agente().get(url).header("range", format!("bytes={desde}-{hasta}")).call().map_err(|e| e.to_string())?;
        let estado = r.status().as_u16();
        if estado != 206 && !(estado == 200 && desde == 0) {
            return Err(format!("YouTube ha contestado {estado}"));
        }
        let mut cuerpo = r.into_body().into_reader();
        let mut b = [0u8; 32 * 1024];
        f.seek(SeekFrom::Start(desde)).map_err(|e| e.to_string())?;
        loop {
            let n = cuerpo.read(&mut b).map_err(|e| e.to_string())?;
            if n == 0 {
                return Ok(());
            }
            f.write_all(&b[..n]).map_err(|e| e.to_string())?;
            let mut e = self.estado.lock().unwrap();
            e.bajado += n as u64;
            if e.parar {
                return Ok(());
            }
            self.cambia.notify_all();
        }
    }

    pub fn error(&self) -> Option<String> {
        self.estado.lock().unwrap().error.clone()
    }
    fn parar(&self) {
        self.estado.lock().unwrap().parar = true;
        self.cambia.notify_all();
    }
}

impl Drop for Descarga {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.ruta);
    }
}

/// Borra lo que dejara a medias una vez anterior.
pub fn limpiar() {
    let _ = std::fs::remove_dir_all(ajustes::cache().join("sonando"));
}

/// Lee de la descarga, y espera si lo que hace falta no ha llegado.
struct Lector {
    d: Arc<Descarga>,
    f: File,
    sitio: u64,
}

impl Lector {
    fn nuevo(d: &Arc<Descarga>) -> std::io::Result<Lector> {
        Ok(Lector { d: d.clone(), f: File::open(&d.ruta)?, sitio: 0 })
    }
}

impl Drop for Lector {
    fn drop(&mut self) {
        // Nadie más va a leerla: que no siga bajando ni se quede en el disco
        self.d.parar();
    }
}

impl Read for Lector {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if self.sitio >= self.d.total || b.is_empty() {
            return Ok(0);
        }
        let hay = {
            let mut e = self.d.estado.lock().unwrap();
            let pide = (self.sitio + 1).min(self.d.total);
            while e.bajado < pide {
                if let Some(t) = &e.error {
                    return Err(std::io::Error::other(t.clone()));
                }
                if e.parar {
                    return Err(std::io::Error::other("parada"));
                }
                e = self.d.cambia.wait_timeout(e, Duration::from_secs(1)).unwrap().0;
            }
            e.bajado - self.sitio
        };
        let n = (b.len() as u64).min(hay) as usize;
        self.f.seek(SeekFrom::Start(self.sitio))?;
        let n = self.f.read(&mut b[..n])?;
        self.sitio += n as u64;
        Ok(n)
    }
}

impl Seek for Lector {
    fn seek(&mut self, a: SeekFrom) -> std::io::Result<u64> {
        let n = match a {
            SeekFrom::Start(n) => n as i64,
            SeekFrom::End(n) => self.d.total as i64 + n,
            SeekFrom::Current(n) => self.sitio as i64 + n,
        };
        self.sitio = u64::try_from(n).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
        Ok(self.sitio)
    }
}

// ── El hilo que toca ────────────────────────────────────────────────────────

pub enum Orden {
    /// Toca ya esta canción.
    Tocar { turno: u64, d: Arc<Descarga>, alto: f32, desde: f32, pausada: bool },
    /// Tenla lista para cuando acabe la que suena.
    Preparar { turno: u64, d: Arc<Descarga>, alto: f32 },
    /// La preparada ya no vale.
    Olvidar,
    Pausar(bool),
    Saltar(f32),
    Parar,
}

/// Lo que pasa, contado a la interfaz.
#[derive(Debug)]
pub enum Suceso {
    Empieza(u64),
    Acaba(u64),
    Falla(u64, String),
}

struct Mando {
    ordenes: Sender<Orden>,
    volumen: AtomicU32,
    normalizar: AtomicBool,
    sitio: AtomicU64,
    fundido: AtomicU32,
}

static MANDO: OnceLock<Mando> = OnceLock::new();

pub fn abrir(contar: impl Fn(Suceso) + Send + 'static) {
    let (tx, rx) = channel();
    let _ = MANDO.set(Mando { ordenes: tx, volumen: AtomicU32::new(0), normalizar: AtomicBool::new(true), sitio: AtomicU64::new(0), fundido: AtomicU32::new(0) });
    std::thread::Builder::new().name("sonido".into()).stack_size(1024 * 1024).spawn(move || hilo(rx, contar)).expect("sin hilos");
}

pub fn mandar(o: Orden) {
    if let Some(m) = MANDO.get() {
        let _ = m.ordenes.send(o);
    }
}
pub fn volumen(v: f32) {
    if let Some(m) = MANDO.get() {
        m.volumen.store(v.to_bits(), Relaxed)
    }
}
pub fn normalizar(si: bool) {
    if let Some(m) = MANDO.get() {
        m.normalizar.store(si, Relaxed)
    }
}
pub fn fundido(segundos: f32) {
    if let Some(m) = MANDO.get() {
        m.fundido.store(segundos.to_bits(), Relaxed)
    }
}
/// Por dónde va la canción, en segundos.
pub fn sitio() -> f32 {
    MANDO.get().map(|m| m.sitio.load(Relaxed) as f32 / 1000.0).unwrap_or(0.0)
}

struct Sonando {
    turno: u64,
    d: Arc<Descarga>,
    p: Player,
    alto: f32,
    dura: f32,
    avisado: bool,
}

fn poner(salida: &MixerDeviceSink, turno: u64, d: Arc<Descarga>, alto: f32, desde: f32) -> Result<Sonando, String> {
    let lector = Lector::nuevo(&d).map_err(|e| e.to_string())?;
    let f = Decoder::builder()
        .with_data(std::io::BufReader::with_capacity(32 * 1024, lector))
        .with_byte_len(d.total)
        .with_hint("m4a")
        .with_mime_type("audio/mp4")
        .with_seekable(true)
        .with_gapless(true)
        .build()
        .map_err(|e| d.error().unwrap_or_else(|| format!("No se entiende el audio ({e})")))?;
    let dura = f.total_duration().map(|x| x.as_secs_f32()).unwrap_or(0.0);
    let p = Player::connect_new(salida.mixer());
    p.pause();
    p.append(f);
    if desde > 0.5 {
        let _ = p.try_seek(Duration::from_secs_f32(desde));
    }
    Ok(Sonando { turno, d, p, alto, dura, avisado: false })
}

/// La salida de sonido ha desaparecido: auriculares desenchufados, el servidor reiniciado…
static ROTA: AtomicBool = AtomicBool::new(false);

fn al_fallar(e: rodio::CpalError) {
    use rodio::CpalErrorKind as K;
    if matches!(e.kind(), K::DeviceNotAvailable | K::HostUnavailable | K::StreamInvalidated) {
        ROTA.store(true, Relaxed);
    }
}

fn hilo(rx: Receiver<Orden>, contar: impl Fn(Suceso)) {
    let m = MANDO.get().expect("mando");
    let mut salida: Option<MixerDeviceSink> = None;
    let mut ahora: Option<Sonando> = None;
    let mut luego: Option<Sonando> = None;
    let mut sale: Option<(Sonando, Instant)> = None; // la que se va en un fundido
    let mut pausada = false;
    let mut parada_desde: Option<Instant> = None;

    let ganancia = |s: &Sonando| {
        let v = f32::from_bits(m.volumen.load(Relaxed));
        // Solo se baja lo que suena más alto de lo normal; subir lo flojo podría distorsionar
        if m.normalizar.load(Relaxed) && s.alto > 0.0 {
            v * 10f32.powf(-s.alto / 20.0)
        } else {
            v
        }
    };

    loop {
        let orden = if ahora.is_some() || luego.is_some() { rx.recv_timeout(Duration::from_millis(60)).ok() } else { rx.recv_timeout(Duration::from_secs(20)).ok() };
        let abre = |salida: &mut Option<MixerDeviceSink>| -> Result<(), String> {
            if salida.is_none() {
                let mut s = DeviceSinkBuilder::from_default_device()
                    .and_then(|b| b.with_error_callback(al_fallar).open_sink_or_fallback())
                    .or_else(|_| DeviceSinkBuilder::open_default_sink())
                    .map_err(|_| "No hay salida de sonido".to_string())?;
                s.log_on_drop(false);
                *salida = Some(s);
            }
            Ok(())
        };
        match orden {
            Some(Orden::Tocar { turno, d, alto, desde, pausada: p }) => {
                ahora = None;
                sale = None;
                pausada = p;
                m.sitio.store((desde * 1000.0) as u64, Relaxed);
                let r = match luego.take() {
                    Some(s) if s.turno == turno && desde < 0.5 => Ok(s),
                    _ => abre(&mut salida).and_then(|_| poner(salida.as_ref().unwrap(), turno, d, alto, desde)),
                };
                match r {
                    Ok(s) => {
                        s.p.set_volume(ganancia(&s));
                        if !pausada {
                            s.p.play();
                        }
                        ahora = Some(s);
                        contar(Suceso::Empieza(turno));
                    }
                    Err(e) => contar(Suceso::Falla(turno, e)),
                }
            }
            Some(Orden::Preparar { turno, d, alto }) => {
                match abre(&mut salida).and_then(|_| poner(salida.as_ref().unwrap(), turno, d, alto, 0.0)) {
                    Ok(s) => luego = Some(s),
                    Err(e) => contar(Suceso::Falla(turno, e)),
                }
            }
            Some(Orden::Olvidar) => luego = None,
            Some(Orden::Pausar(si)) => {
                pausada = si;
                sale = None;
                if let Some(s) = &ahora {
                    if si {
                        s.p.pause()
                    } else {
                        s.p.play()
                    }
                }
            }
            Some(Orden::Saltar(a)) => {
                if let Some(s) = &ahora {
                    m.sitio.store((a * 1000.0) as u64, Relaxed);
                    if let Err(e) = s.p.try_seek(Duration::from_secs_f32(a.max(0.0))) {
                        if s.d.error().is_some() {
                            contar(Suceso::Falla(s.turno, e.to_string()));
                        }
                    }
                }
            }
            Some(Orden::Parar) => {
                ahora = None;
                luego = None;
                sale = None;
                m.sitio.store(0, Relaxed);
            }
            None => {}
        }

        // Sin salida se suelta todo; la interfaz la vuelve a pedir y sigue donde iba
        if ROTA.swap(false, Relaxed) {
            salida = None;
            luego = None;
            sale = None;
            if let Some(s) = ahora.take() {
                contar(Suceso::Falla(s.turno, "Se ha cortado el sonido".into()));
            }
        }

        // El volumen y los fundidos
        let fundido = f32::from_bits(m.fundido.load(Relaxed));
        if let Some((s, desde)) = &sale {
            let k = (desde.elapsed().as_secs_f32() / fundido.max(0.1)).min(1.0);
            s.p.set_volume(ganancia(s) * (k * std::f32::consts::FRAC_PI_2).cos());
            if let Some(n) = &ahora {
                n.p.set_volume(ganancia(n) * (k * std::f32::consts::FRAC_PI_2).sin());
            }
            if k >= 1.0 || s.p.empty() {
                sale = None;
            }
        } else if let Some(s) = &ahora {
            s.p.set_volume(ganancia(s));
        }

        // ¿Se acaba?
        let mut cambio = false;
        if let Some(s) = &mut ahora {
            let sitio = s.p.get_pos().as_secs_f32();
            m.sitio.store((sitio * 1000.0) as u64, Relaxed);
            let acaba = s.p.empty();
            let funde = fundido > 0.0 && s.dura > fundido * 2.0 && s.dura - sitio <= fundido && luego.is_some() && !pausada;
            if (acaba || funde) && !s.avisado {
                s.avisado = true;
                if acaba && s.dura > 0.0 && sitio < s.dura - 8.0 {
                    if let Some(e) = s.d.error() {
                        contar(Suceso::Falla(s.turno, e));
                        continue;
                    }
                }
                cambio = true;
                if funde && !acaba {
                    contar(Suceso::Acaba(s.turno));
                }
            }
        }
        if cambio {
            let vieja = ahora.take().unwrap();
            let acabada = vieja.p.empty();
            let turno = vieja.turno;
            if let Some(n) = luego.take() {
                // Sin hueco: la siguiente ya está descodificada y esperando
                n.p.set_volume(if acabada { ganancia(&n) } else { 0.0 });
                n.p.play();
                m.sitio.store(0, Relaxed);
                let t = n.turno;
                ahora = Some(n);
                if acabada {
                    contar(Suceso::Acaba(turno));
                } else {
                    sale = Some((vieja, Instant::now()));
                }
                contar(Suceso::Empieza(t));
            } else {
                contar(Suceso::Acaba(turno));
            }
        }

        // Sin música un rato, se suelta la tarjeta de sonido
        let quieta = ahora.is_none() || pausada;
        match (quieta, parada_desde) {
            (true, None) => parada_desde = Some(Instant::now()),
            (true, Some(t)) if t.elapsed() > Duration::from_secs(60) && ahora.is_none() && luego.is_none() && salida.is_some() => salida = None,
            (false, _) => parada_desde = None,
            _ => {}
        }
    }
}

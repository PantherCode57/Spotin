//! La música, vista desde la interfaz: qué suena, qué viene después, la letra y los mandos.
use crate::app::{app, c, modelo, pedir_mas, App, Origen, Ruta};
use crate::audio::{self, Descarga, Orden, Suceso};
use crate::cola::{Contexto, Repetir, Sigue};
use crate::imagenes::{self, Forma};
use crate::spotify::{self as s, Cosa, Letra, Pista, Tipo};
use crate::youtube::{self, Audio};
use crate::{ajustes, letras, red, texto, A, FilaCola, Ventana};
use slint::{ComponentHandle, Global, Image, Model, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

struct Preparada {
    id: String,
    turno: u64,
    d: Arc<Descarga>,
    a: Audio,
}

#[derive(Default)]
pub struct Estado {
    sonando: Cell<bool>,
    cargando: Cell<bool>,
    /// La canción que el hilo de sonido tiene entre manos.
    turno: Cell<u64>,
    cuenta: Cell<u64>,
    cargada: Cell<bool>,
    desde: Cell<f32>,
    preparada: RefCell<Option<Preparada>>,
    preparando: RefCell<String>,
    fallos: Cell<u32>,
    reintento: RefCell<String>,
    fuente: RefCell<HashMap<String, (u32, String)>>,
    completar: Cell<u64>,
    reloj: slint::Timer,
    guardar: slint::Timer,
    letra: RefCell<Option<Letra>>,
    letra_de: RefCell<String>,
    letras: RefCell<HashMap<String, Option<Letra>>>,
    artistas: RefCell<HashMap<String, (String, u64, String, String)>>,
    pub px_panel: Cell<u16>,
    pub px_completa: Cell<u16>,
    pub px_tarjeta: Cell<u16>,
    m_cola: RefCell<Option<Rc<VecModel<FilaCola>>>>,
    cola_pistas: RefCell<Vec<Option<Arc<Pista>>>>,
    parecidas_de: RefCell<String>,
}

// El oído no es lineal: al cuadrado, la mitad del mando suena a la mitad
fn ganancia() -> f32 {
    if ajustes::si("mudo") {
        0.0
    } else {
        (ajustes::numero("volumen") as f32).clamp(0.0, 1.0).powi(2)
    }
}

impl App {
    // ── Poner música ────────────────────────────────────────────────────────

    pub fn poner_musica(&self, lista: Vec<Arc<Pista>>, i: Option<usize>, ctx: Contexto, sigue: Option<(Origen, u32, u32)>) {
        let p = self.cola.borrow_mut().poner(lista, i, ctx);
        let Some(p) = p else { return self.aviso("Aquí no hay canciones para escuchar") };
        let n = self.son.completar.get() + 1;
        self.son.completar.set(n);
        self.sonar(p, 0.0, false);
        if let Some((o, leidos, total)) = sigue {
            self.completar(n, o, leidos, total);
        }
    }

    /// Va trayendo lo que falte de la lista que suena.
    fn completar(&self, n: u64, o: Origen, leidos: u32, total: u32) {
        if leidos >= total || leidos >= 3000 {
            return;
        }
        let q = o.clone();
        red::lanzar(move || pedir_mas(&q, leidos), move |r| {
            let a = app();
            if a.son.completar.get() != n {
                return;
            }
            if let Ok((l, leidas)) = r {
                if leidas == 0 {
                    return;
                }
                a.cola.borrow_mut().anadir(l);
                a.cola_cambia();
                a.completar(n, o, leidos + leidas, total);
            }
        });
    }

    pub fn tocar_cosa(&self, co: &Cosa) {
        let uri = co.uri();
        if co.tipo == Tipo::Pista {
            if let Some(p) = co.pista.clone() {
                let suena = self.cola.borrow().actual.as_ref().is_some_and(|x| x.id == p.id);
                if suena {
                    return self.alternar();
                }
                self.poner_musica(vec![p], Some(0), Contexto { uri, nombre: co.nombre.clone() }, None);
            }
            return;
        }
        if self.cola.borrow().actual.is_some() && self.cola.borrow().contexto.uri == uri {
            return self.alternar();
        }
        let (id, tipo, nombre) = (co.id.clone(), co.tipo, co.nombre.clone());
        red::lanzar(
            move || match tipo {
                Tipo::Lista => s::lista(&id, 0).map(|f| (f.pistas, Some((Origen::Lista(id), f.leidos, f.total)))),
                Tipo::Album => s::album(&id, 0).map(|f| (f.pistas, Some((Origen::Album(id), f.leidos, f.total)))),
                Tipo::Gustos => s::gustos(0).map(|f| (f.pistas, Some((Origen::Gustos, f.leidos, f.total)))),
                _ => s::artista(&id).map(|f| (f.populares, None)),
            },
            move |r| {
                let a = app();
                match r {
                    Ok((l, sigue)) => a.poner_musica(l, None, Contexto { uri, nombre }, sigue),
                    Err(f) => a.aviso(&f.texto),
                }
            },
        );
    }

    fn otro_turno(&self) -> u64 {
        let n = self.son.cuenta.get() + 1;
        self.son.cuenta.set(n);
        n
    }

    fn sonar(&self, p: Arc<Pista>, desde: f32, pausada: bool) {
        let son = &self.son;
        let lista = son.preparada.borrow_mut().take().filter(|x| x.id == p.id);
        let t = lista.as_ref().map(|x| x.turno).unwrap_or_else(|| self.otro_turno());
        son.turno.set(t);
        son.sonando.set(!pausada);
        son.cargando.set(true);
        son.cargada.set(true);
        son.desde.set(desde);
        self.pista_cambia();
        if let Some(x) = lista {
            son.fuente.borrow_mut().insert(p.id.clone(), (x.a.kbps, x.a.video.clone()));
            return audio::mandar(Orden::Tocar { turno: t, d: x.d, alto: x.a.alto, desde, pausada });
        }
        audio::mandar(Orden::Parar);
        let calidad = ajustes::texto("calidad");
        let q = p.clone();
        red::lanzar(
            move || {
                let a = youtube::audio(&q, &calidad)?;
                Ok::<_, String>((a.clone(), Descarga::empezar(a)?))
            },
            move |r| {
                let a = app();
                if a.son.turno.get() != t {
                    return;
                }
                match r {
                    Ok((au, d)) => {
                        a.son.fuente.borrow_mut().insert(p.id.clone(), (au.kbps, au.video.clone()));
                        audio::mandar(Orden::Tocar { turno: t, d, alto: au.alto, desde: a.son.desde.get(), pausada: !a.son.sonando.get() });
                        a.pintar_fuente();
                    }
                    Err(e) => a.no_suena(&p, &e),
                }
            },
        );
    }

    fn no_suena(&self, p: &Arc<Pista>, motivo: &str) {
        let son = &self.son;
        son.cargando.set(false);
        son.cargada.set(false);
        son.fallos.set(son.fallos.get() + 1);
        self.aviso(&format!("{}: {motivo}", p.nombre));
        // Si el problema es de esta canción, se pasa a la siguiente; si es de la conexión, no
        let suya = ["No he encontrado", "no está disponible", "por la edad"].iter().any(|t| motivo.contains(t));
        let hay = self.cola.borrow().proxima(true).is_some();
        if suya && hay && son.fallos.get() < 4 {
            let t = son.turno.get();
            slint::Timer::single_shot(Duration::from_millis(1800), move || {
                let a = app();
                if a.son.turno.get() == t {
                    a.siguiente();
                }
            });
        } else {
            son.sonando.set(false);
        }
        self.estado_cambia();
    }

    pub fn suceso(&self, x: Suceso) {
        let son = &self.son;
        match x {
            Suceso::Empieza(t) if t == son.turno.get() => {
                son.cargando.set(false);
                son.fallos.set(0);
                self.estado_cambia();
            }
            Suceso::Empieza(t) => {
                // El hilo de sonido ha enlazado solo con la que estaba lista
                let es = son.preparada.borrow().as_ref().is_some_and(|p| p.turno == t);
                if !es {
                    return;
                }
                let pr = son.preparada.borrow_mut().take().unwrap();
                son.turno.set(t);
                son.cargando.set(false);
                son.fuente.borrow_mut().insert(pr.id.clone(), (pr.a.kbps, pr.a.video));
                let una = self.cola.borrow().repetir == Repetir::Una;
                if !una {
                    let _ = self.cola.borrow_mut().siguiente();
                }
                self.pista_cambia();
            }
            Suceso::Acaba(t) if t == son.turno.get() => {
                if son.preparada.borrow().is_some() {
                    return; // ahora llega el «Empieza» de la siguiente
                }
                let una = self.cola.borrow().repetir == Repetir::Una;
                let actual = self.cola.borrow().actual.clone();
                match actual {
                    Some(p) if una => self.sonar(p, 0.0, false),
                    _ => self.siguiente(),
                }
            }
            Suceso::Falla(t, e) if t == son.turno.get() => {
                let Some(p) = self.cola.borrow().actual.clone() else { return };
                // Se ha cortado: se pide otra dirección una vez y se sigue donde estaba
                if son.reintento.borrow().as_str() != p.id && !e.contains("salida de sonido") {
                    *son.reintento.borrow_mut() = p.id.clone();
                    let donde = audio::sitio();
                    return self.sonar(p, donde, !son.sonando.get());
                }
                son.reintento.borrow_mut().clear();
                self.no_suena(&p, if e.contains("salida de sonido") { &e } else { "no se puede escuchar ahora" });
            }
            Suceso::Falla(t, _) => {
                let es = son.preparada.borrow().as_ref().is_some_and(|p| p.turno == t);
                if es {
                    *son.preparada.borrow_mut() = None;
                }
            }
            _ => {}
        }
    }

    // ── Mandos ──────────────────────────────────────────────────────────────

    pub fn alternar(&self) {
        let son = &self.son;
        let Some(p) = self.cola.borrow().actual.clone() else { return };
        if son.sonando.get() {
            son.sonando.set(false);
            audio::mandar(Orden::Pausar(true));
        } else if !son.cargada.get() {
            return self.sonar(p, son.desde.get(), false);
        } else {
            son.sonando.set(true);
            audio::mandar(Orden::Pausar(false));
        }
        self.estado_cambia();
    }
    pub fn sonando(&self) -> bool {
        self.son.sonando.get()
    }

    pub fn siguiente(&self) {
        let r = self.cola.borrow_mut().siguiente();
        match r {
            Sigue::Esta(p) => self.sonar(p, 0.0, false),
            Sigue::Nada if ajustes::si("seguir") => self.seguir_con_parecidas(),
            Sigue::Nada => self.parar(),
        }
    }

    fn seguir_con_parecidas(&self) {
        let Some(p) = self.cola.borrow().actual.clone() else { return self.parar() };
        if self.son.parecidas_de.borrow().as_str() == p.id {
            return;
        }
        *self.son.parecidas_de.borrow_mut() = p.id.clone();
        let id = p.id.clone();
        red::lanzar(move || s::parecidas(&id), move |r| {
            let a = app();
            a.son.parecidas_de.borrow_mut().clear();
            if a.cola.borrow().actual.as_ref().map(|x| &x.id) != Some(&p.id) {
                return;
            }
            let ya: Vec<String> = a.cola.borrow().lista.iter().map(|x| x.id.clone()).collect();
            let mas: Vec<_> = r.unwrap_or_default().into_iter().filter(|x| !ya.contains(&x.id)).collect();
            if mas.is_empty() {
                return a.parar();
            }
            {
                let mut q = a.cola.borrow_mut();
                q.anadir(mas);
                q.contexto = Contexto { uri: String::new(), nombre: "Recomendadas".into() };
            }
            a.siguiente();
        });
    }

    fn parar(&self) {
        self.son.sonando.set(false);
        self.son.cargada.set(false);
        self.son.desde.set(0.0);
        audio::mandar(Orden::Parar);
        self.estado_cambia();
        self.tiempo();
    }

    pub fn anterior(&self) {
        if self.donde() > 3.0 {
            return self.saltar(0.0);
        }
        let p = self.cola.borrow_mut().anterior();
        match p {
            Some(p) => self.sonar(p, 0.0, false),
            None => self.saltar(0.0),
        }
    }

    pub fn dura(&self) -> f32 {
        self.cola.borrow().actual.as_ref().map(|p| p.ms as f32 / 1000.0).unwrap_or(0.0)
    }
    pub fn donde(&self) -> f32 {
        if self.son.cargada.get() && !self.son.cargando.get() { audio::sitio() } else { self.son.desde.get() }
    }
    pub fn saltar(&self, a: f32) {
        let a = a.clamp(0.0, (self.dura() - 0.5).max(0.0));
        self.son.desde.set(a);
        if self.son.cargada.get() {
            audio::mandar(Orden::Saltar(a));
        }
        self.tiempo_en(a);
        crate::mpris::saltado(a);
    }

    pub fn volumen(&self, v: f32) {
        ajustes::poner("volumen", (v.clamp(0.0, 1.0) as f64 * 1000.0).round() / 1000.0);
        if v > 0.0 {
            ajustes::poner("mudo", false);
        }
        self.volumen_cambia();
    }
    fn volumen_cambia(&self) {
        audio::volumen(ganancia());
        self.e(|e| {
            e.set_volumen(ajustes::numero("volumen") as f32);
            e.set_mudo(ajustes::si("mudo"));
        });
    }

    pub fn aleatorio(&self) {
        let si = !self.cola.borrow().aleatorio;
        self.cola.borrow_mut().poner_aleatorio(si);
        ajustes::poner("aleatorio", si);
        self.cola_cambia();
        self.estado_cambia();
    }
    pub fn repetir(&self) {
        let r = self.cola.borrow().repetir.otro();
        self.cola.borrow_mut().repetir = r;
        ajustes::poner("repetir", r.texto());
        self.cola_cambia();
        self.estado_cambia();
    }

    // ── La cola ─────────────────────────────────────────────────────────────

    pub fn encolar(&self, l: Vec<Arc<Pista>>) {
        if l.is_empty() {
            return;
        }
        if self.cola.borrow().actual.is_none() {
            return self.poner_musica(l, Some(0), Contexto::default(), None);
        }
        let n = l.len();
        self.cola.borrow_mut().manual.extend(l);
        self.cola_cambia();
        self.aviso(&if n == 1 { "Añadida a la cola".to_string() } else { format!("{n} canciones añadidas a la cola") });
    }

    pub fn encolar_cosa(&self, co: &Cosa) {
        let (id, tipo) = (co.id.clone(), co.tipo);
        red::lanzar(
            move || match tipo {
                Tipo::Album => s::album(&id, 0).map(|f| f.pistas),
                Tipo::Gustos => s::gustos(0).map(|f| f.pistas),
                _ => s::lista(&id, 0).map(|f| f.pistas),
            },
            |r| match r {
                Ok(l) => app().encolar(l),
                Err(f) => app().aviso(&f.texto),
            },
        );
    }

    pub fn radio(&self, p: Arc<Pista>) {
        let id = p.id.clone();
        red::lanzar(
            move || match s::radio(&id) {
                Ok(Some(l)) => Ok((Some(l), vec![])),
                _ => s::parecidas(&id).map(|l| (None, l)),
            },
            move |r| {
                let a = app();
                match r {
                    Ok((Some(l), _)) => a.ir(Ruta::Lista(l)),
                    Ok((None, l)) if !l.is_empty() => {
                        let nombre = format!("Radio de {}", p.nombre);
                        let mut v = vec![p];
                        v.extend(l);
                        a.poner_musica(v, Some(0), Contexto { uri: String::new(), nombre }, None);
                    }
                    Ok(_) => a.aviso("No hay radio para esta canción"),
                    Err(f) => a.aviso(&f.texto),
                }
            },
        );
    }

    /// Cambia lo que viene después: lo que estaba listo puede no valer.
    fn cola_cambia(&self) {
        let p = self.cola.borrow().proxima(false).map(|x| x.id.clone());
        let vale = self.son.preparada.borrow().as_ref().map(|x| Some(&x.id) == p.as_ref()).unwrap_or(true);
        if !vale {
            self.olvidar_preparada();
        }
        self.pintar_sigue();
        self.pintar_cola();
    }
    pub fn olvidar_preparada(&self) {
        *self.son.preparada.borrow_mut() = None;
        self.son.preparando.borrow_mut().clear();
        audio::mandar(Orden::Olvidar);
    }

    fn preparar(&self) {
        let son = &self.son;
        if son.preparada.borrow().is_some() || !son.preparando.borrow().is_empty() || son.cargando.get() || !son.sonando.get() {
            return;
        }
        let Some(p) = self.cola.borrow().proxima(false) else { return };
        *son.preparando.borrow_mut() = p.id.clone();
        let t = self.otro_turno();
        let calidad = ajustes::texto("calidad");
        let q = p.clone();
        red::lanzar(
            move || {
                let a = youtube::audio(&q, &calidad)?;
                Ok::<_, String>((a.clone(), Descarga::empezar(a)?))
            },
            move |r| {
                let a = app();
                let sigue = a.son.preparando.borrow().as_str() == p.id;
                let toca = a.cola.borrow().proxima(false).is_some_and(|x| x.id == p.id);
                match r {
                    Ok((au, d)) if sigue && toca => {
                        audio::mandar(Orden::Preparar { turno: t, d: d.clone(), alto: au.alto });
                        *a.son.preparada.borrow_mut() = Some(Preparada { id: p.id.clone(), turno: t, d, a: au });
                        a.son.preparando.borrow_mut().clear();
                    }
                    // Que no lo intente en cada latido: se verá al llegar
                    Err(_) if sigue => *a.son.preparando.borrow_mut() = "no".into(),
                    _ => a.son.preparando.borrow_mut().clear(),
                }
            },
        );
    }

    // ── Enseñarlo ───────────────────────────────────────────────────────────

    fn pista_cambia(&self) {
        self.son.preparando.borrow_mut().clear();
        let Some(p) = self.cola.borrow().actual.clone() else { return };
        let ctx = self.cola.borrow().contexto.clone();
        self.e(|e| {
            e.set_hay(true);
            e.set_titulo(p.nombre.as_str().into());
            e.set_artistas(p.quienes().into());
            e.set_total(texto::tiempo(p.ms as u64).into());
            e.set_guardada(self.guardado(&p.uri()));
            e.set_hay_foto(false);
            e.set_hay_foto_grande(false);
            e.set_hay_foto_completa(false);
            e.set_np_contexto(if ctx.nombre.is_empty() { p.album.nombre.as_str() } else { ctx.nombre.as_str() }.into());
            e.set_np_artista("".into());
            e.set_np_oyentes("".into());
            e.set_np_bio("".into());
            e.set_hay_np_artista_foto(false);
        });
        let id = p.id.clone();
        imagenes::pedir(&p.foto.chica, 56, Forma::Esquinas(4), move |img| {
            let a = app();
            if a.es_actual(&id) {
                a.e(|e| {
                    e.set_foto(img.clone());
                    e.set_hay_foto(true);
                })
            }
        });
        self.foto_panel();
        self.foto_completa();
        let id = p.id.clone();
        imagenes::color(&p.foto.chica, move |x| {
            let a = app();
            if a.es_actual(&id) {
                a.e(|e| e.set_letra_color(c(x)))
            }
        });
        self.preguntar(vec![p.uri()]);
        self.pintar_fuente();
        self.pintar_sobre();
        self.tiempo_en(self.son.desde.get());
        self.cola_cambia();
        self.estado_cambia();
        self.marcar();
        self.poner_letra();
        self.apuntar();
        crate::mpris::pista(&p);
    }

    fn es_actual(&self, id: &str) -> bool {
        self.cola.borrow().actual.as_ref().is_some_and(|x| x.id == id)
    }

    pub fn repasar_guardada(&self) {
        let u = self.cola.borrow().actual.as_ref().map(|p| p.uri());
        if let Some(u) = u {
            self.preguntar(vec![u]);
        }
    }

    fn foto_panel(&self) {
        let Some(p) = self.cola.borrow().actual.clone() else { return };
        let px = self.son.px_panel.get();
        // Solo si el panel está a la vista: es la foto más grande de todas
        if px == 0 || self.e(|e| e.get_panel()) != 1 {
            return;
        }
        let id = p.id.clone();
        let radio = (8.0 * imagenes::escala()).round() as u16;
        imagenes::pedir_px(&p.foto.grande, px, Forma::Esquinas(radio), move |img| {
            let a = app();
            if a.es_actual(&id) {
                a.e(|e| {
                    e.set_foto_grande(img.clone());
                    e.set_hay_foto_grande(true);
                })
            }
        });
    }
    fn foto_completa(&self) {
        let Some(p) = self.cola.borrow().actual.clone() else { return };
        let px = self.son.px_completa.get();
        if px == 0 || !self.e(|e| e.get_completa()) {
            return;
        }
        let id = p.id.clone();
        let radio = (8.0 * imagenes::escala()).round() as u16;
        imagenes::pedir_px(&p.foto.grande, px, Forma::Esquinas(radio), move |img| {
            let a = app();
            if a.es_actual(&id) {
                a.e(|e| {
                    e.set_foto_completa(img.clone());
                    e.set_hay_foto_completa(true);
                })
            }
        });
    }

    fn pintar_fuente(&self) {
        let Some(p) = self.cola.borrow().actual.clone() else { return };
        let t = match self.son.fuente.borrow().get(&p.id) {
            Some((k, _)) if *k > 0 => format!("Sonido: YouTube Music, AAC a {k} kbps"),
            _ => "Sonido: YouTube Music".into(),
        };
        self.e(|e| e.set_np_fuente(t.into()));
    }

    /// Quién canta, en el panel.
    fn pintar_sobre(&self) {
        if self.e(|e| e.get_panel()) != 1 {
            return;
        }
        let Some(p) = self.cola.borrow().actual.clone() else { return };
        let Some(q) = p.artistas.first().filter(|x| !x.id.is_empty()).cloned() else { return };
        let visto = self.son.artistas.borrow().get(&q.id).cloned();
        let pinta = |a: &App, d: (String, u64, String, String)| {
            a.e(|e| {
                e.set_np_artista(d.0.as_str().into());
                e.set_np_oyentes(if d.1 > 0 { format!("{} oyentes mensuales", texto::numero(d.1)) } else { String::new() }.into());
                e.set_np_bio(d.2.as_str().into());
            });
            let id = a.cola.borrow().actual.as_ref().map(|x| x.id.clone()).unwrap_or_default();
            let w = (320.0 * imagenes::escala()) as u16;
            let h = (190.0 * imagenes::escala()) as u16;
            imagenes::pedir_px(&d.3, w, Forma::Ancha(h), move |img| {
                let a = app();
                if a.es_actual(&id) {
                    a.e(|e| {
                        e.set_np_artista_foto(img.clone());
                        e.set_hay_np_artista_foto(true);
                    })
                }
            });
        };
        if let Some(d) = visto {
            return pinta(self, d);
        }
        let id = q.id.clone();
        let pista = p.id.clone();
        red::lanzar(move || s::artista(&id), move |r| {
            let a = app();
            let Ok(f) = r else { return };
            // Solo se guarda lo que se enseña
            let bio: String = f.biografia.chars().take(260).collect();
            let foto = if f.cabecera.is_empty() { f.cosa.foto.grande.clone() } else { f.cabecera.clone() };
            let d = (f.cosa.nombre.clone(), f.oyentes, bio, foto);
            let mut m = a.son.artistas.borrow_mut();
            if m.len() > 60 {
                m.clear();
            }
            m.insert(q.id.clone(), d.clone());
            drop(m);
            if a.es_actual(&pista) {
                pinta(&a, d);
            }
        });
    }

    fn fila_cola(p: &Pista, clase: i32, indice: usize) -> FilaCola {
        FilaCola { clase, indice: indice as i32, titulo: p.nombre.as_str().into(), artistas: p.quienes().into(), explicita: p.explicita, ..Default::default() }
    }

    fn pintar_sigue(&self) {
        let p = self.cola.borrow().proxima(true);
        self.e(|e| match &p {
            Some(p) => {
                let antes = e.get_np_sigue();
                if antes.titulo != p.nombre.as_str() || !e.get_hay_np_sigue() {
                    e.set_np_sigue(Self::fila_cola(p, 3, 1));
                }
                e.set_hay_np_sigue(true);
            }
            None => e.set_hay_np_sigue(false),
        });
        if let Some(p) = p {
            let n = p.nombre.clone();
            imagenes::pedir(&p.foto.chica, 48, Forma::Esquinas(4), move |img| {
                app().e(|e| {
                    let mut f = e.get_np_sigue();
                    if f.titulo == n.as_str() {
                        f.foto = img.clone();
                        f.hay_foto = true;
                        e.set_np_sigue(f);
                    }
                })
            });
        }
    }

    pub fn pintar_cola(&self) {
        if self.e(|e| e.get_panel()) != 2 {
            *self.son.m_cola.borrow_mut() = None;
            self.son.cola_pistas.borrow_mut().clear();
            return self.e(|e| e.set_cola(modelo(vec![])));
        }
        let mut filas: Vec<(FilaCola, Option<Arc<Pista>>)> = vec![];
        let tit = |t: String, vaciable: bool| (FilaCola { clase: 0, indice: i32::from(vaciable), titulo: t.into(), ..Default::default() }, None);
        {
            let q = self.cola.borrow();
            if self.e(|e| e.get_cola_oidas()) {
                for (i, p) in q.oidas.iter().enumerate() {
                    filas.push((Self::fila_cola(p, 4, i), Some(p.clone())));
                }
            } else if let Some(p) = &q.actual {
                filas.push(tit("Sonando ahora".into(), false));
                filas.push((Self::fila_cola(p, 1, 0), Some(p.clone())));
                if !q.manual.is_empty() {
                    filas.push(tit("En la cola".into(), true));
                    for (i, p) in q.manual.iter().enumerate() {
                        filas.push((Self::fila_cola(p, 2, i), Some(p.clone())));
                    }
                }
                let despues = q.por_venir(40);
                if !despues.is_empty() {
                    filas.push(tit(if q.contexto.nombre.is_empty() { "A continuación".into() } else { format!("A continuación de: {}", q.contexto.nombre) }, false));
                    for (i, p) in despues.into_iter().enumerate() {
                        filas.push((Self::fila_cola(&p, 3, i + 1), Some(p)));
                    }
                }
            }
        }
        let (f, p): (Vec<_>, Vec<_>) = filas.into_iter().unzip();
        let m = Rc::new(VecModel::from(f));
        for (i, x) in p.iter().enumerate() {
            let Some(x) = x else { continue };
            let md = m.clone();
            imagenes::pedir(&x.foto.chica, 48, Forma::Esquinas(4), move |img| {
                if let Some(mut f) = md.row_data(i) {
                    f.foto = img.clone();
                    f.hay_foto = true;
                    md.set_row_data(i, f);
                }
            });
        }
        *self.son.cola_pistas.borrow_mut() = p;
        *self.son.m_cola.borrow_mut() = Some(m.clone());
        self.e(|e| e.set_cola(ModelRc::from(m)));
    }

    pub fn estado_cambia(&self) {
        let son = &self.son;
        let q = self.cola.borrow();
        self.e(|e| {
            e.set_sonando(son.sonando.get());
            e.set_esperando(son.cargando.get());
            e.set_aleatorio(q.aleatorio);
            e.set_repetir(match q.repetir {
                Repetir::No => 0,
                Repetir::Todo => 1,
                Repetir::Una => 2,
            });
        });
        drop(q);
        if son.sonando.get() {
            if !son.reloj.running() {
                son.reloj.start(slint::TimerMode::Repeated, Duration::from_millis(250), || app().latido());
            }
        } else {
            son.reloj.stop();
            self.apuntar();
        }
        crate::mpris::estado(son.sonando.get(), self.cola.borrow().actual.is_some(), &self.cola.borrow());
    }

    fn latido(&self) {
        self.e(|e| e.set_latido((e.get_latido() + 1) % 3600));
        self.tiempo();
        let (t, d) = (self.donde(), self.dura());
        if t > 10.0 || (d > 0.0 && d - t < 40.0 && t > 2.0) {
            self.preparar();
        }
        self.letra_linea();
    }

    fn tiempo(&self) {
        self.tiempo_en(self.donde())
    }
    fn tiempo_en(&self, t: f32) {
        let d = self.dura();
        self.e(|e| {
            // Una vez por segundo: dibujar más a menudo gasta y no se nota
            let x = texto::tiempo((t.max(0.0) * 1000.0) as u64);
            let k = if d > 0.0 { (t / d).clamp(0.0, 1.0) } else { 0.0 };
            if e.get_tiempo() != x.as_str() || (e.get_avance() - k).abs() > 0.02 {
                e.set_tiempo(x.into());
                e.set_avance(k);
            }
        });
        crate::mpris::sitio(t);
    }

    // ── Letra ───────────────────────────────────────────────────────────────

    pub fn poner_letra(&self) {
        let ver = self.ruta() == Ruta::Letra || self.e(|e| e.get_completa() && e.get_completa_letra());
        if !ver {
            return;
        }
        let Some(p) = self.cola.borrow().actual.clone() else { return self.e(|e| e.set_letra_estado(0)) };
        if *self.son.letra_de.borrow() == p.id && self.e(|e| e.get_letra_estado()) >= 2 {
            return self.letra_linea();
        }
        *self.son.letra_de.borrow_mut() = p.id.clone();
        self.e(|e| {
            e.set_letra_estado(1);
            e.set_letra_ahora(-1);
            e.set_letra(modelo(vec![]));
        });
        let vista = self.son.letras.borrow().get(&p.id).cloned();
        if let Some(l) = vista {
            return self.letra_llega(l);
        }
        let q = p.clone();
        red::lanzar(move || letras::letra(&q), move |l| {
            let a = app();
            let mut m = a.son.letras.borrow_mut();
            if m.len() > 12 {
                m.clear();
            }
            m.insert(p.id.clone(), l.clone());
            drop(m);
            if *a.son.letra_de.borrow() == p.id {
                a.letra_llega(l);
            }
        });
    }

    fn letra_llega(&self, l: Option<Letra>) {
        self.e(|e| match &l {
            Some(l) => {
                e.set_letra_al_ritmo(l.al_ritmo);
                e.set_letra_fuente(l.fuente.as_str().into());
                e.set_letra(modelo(l.lineas.iter().map(|x| x.1.as_str().into()).collect()));
                e.set_letra_estado(3);
            }
            None => e.set_letra_estado(2),
        });
        *self.son.letra.borrow_mut() = l;
        slint::Timer::single_shot(Duration::from_millis(60), || app().letra_linea());
    }

    fn letra_linea(&self) {
        if self.e(|e| e.get_letra_estado()) != 3 {
            return;
        }
        let n = {
            let l = self.son.letra.borrow();
            let Some(l) = l.as_ref().filter(|l| l.al_ritmo) else { return };
            let ms = (self.donde() * 1000.0) as u32 + 200;
            l.lineas.partition_point(|x| x.0 <= ms) as i32 - 1
        };
        self.e(|e| {
            if e.get_letra_ahora() != n {
                e.set_letra_ahora(n)
            }
        });
    }

    // ── Seguir donde se dejó ────────────────────────────────────────────────

    pub fn apuntar(&self) {
        let v = self.cola.borrow().a_json(self.donde());
        ajustes::poner("cola", v);
        self.son.guardar.start(slint::TimerMode::SingleShot, Duration::from_secs(2), ajustes::guardar);
    }

    pub fn recuperar(&self) {
        let v = ajustes::valor("cola");
        let d = self.cola.borrow_mut().recuperar(&v);
        if let Some(d) = d {
            self.son.desde.set(d);
            self.pista_cambia();
        }
        self.volumen_cambia();
        audio::normalizar(ajustes::si("normalizar"));
        audio::fundido(ajustes::numero("fundido") as f32);
        self.estado_cambia();
    }

    pub fn ver_panel(&self, n: i32) {
        self.e(|e| e.set_panel(n));
        if n < 2 {
            ajustes::poner("panel", n == 1);
            ajustes::guardar();
        }
        self.foto_panel();
        self.pintar_sobre();
        self.pintar_cola();
    }

    pub fn completa(&self, si: bool) {
        if si && self.cola.borrow().actual.is_none() {
            return;
        }
        self.e(|e| e.set_completa(si));
        self.ventana().window().set_fullscreen(si);
        if si {
            self.foto_completa();
            self.poner_letra();
        } else {
            self.e(|e| {
                e.set_foto_completa(Image::default());
                e.set_hay_foto_completa(false);
                e.set_completa_letra(false);
            });
        }
        self.ventana().invoke_enfocar();
    }

    /// Las teclas de toda la ventana. Devuelve si era una de ellas.
    fn tecla(&self, t: &str, ctrl: bool, mayus: bool, alt: bool) -> bool {
        use slint::platform::Key;
        if self.e(|e| e.get_intro()) {
            self.e(|e| e.set_intro(false));
            return true;
        }
        let es = |k: Key| slint::SharedString::from(k).as_str() == t;
        let min = t.to_lowercase();
        let vol = ajustes::numero("volumen") as f32;
        let hecho = |f: &dyn Fn()| {
            f();
            true
        };
        if es(Key::Escape) {
            if self.e(|e| e.get_menu()) {
                return hecho(&|| self.cerrar_menu());
            }
            if self.e(|e| e.get_dialogo()) {
                return hecho(&|| A::get(&self.ventana()).invoke_dialogo(false, "".into()));
            }
            if self.e(|e| e.get_completa()) {
                return hecho(&|| self.completa(false));
            }
            return false;
        }
        if es(Key::F11) {
            let si = !self.e(|e| e.get_completa());
            return hecho(&|| self.completa(si));
        }
        if ctrl {
            return match min.as_str() {
                "k" | "l" => hecho(&|| self.ventana().invoke_enfocar_busqueda()),
                "s" => hecho(&|| self.aleatorio()),
                "r" => hecho(&|| self.repetir()),
                "q" => hecho(&|| A::get(&self.ventana()).invoke_cerrar()),
                _ if es(Key::RightArrow) => hecho(&|| self.siguiente()),
                _ if es(Key::LeftArrow) => hecho(&|| self.anterior()),
                _ if es(Key::UpArrow) => hecho(&|| self.volumen(vol + 0.05)),
                _ if es(Key::DownArrow) => hecho(&|| self.volumen(vol - 0.05)),
                _ => false,
            };
        }
        if alt && es(Key::LeftArrow) {
            return hecho(&|| self.atras());
        }
        if alt && es(Key::RightArrow) {
            return hecho(&|| self.adelante());
        }
        if mayus && es(Key::RightArrow) {
            return hecho(&|| self.saltar(self.donde() + 5.0));
        }
        if mayus && es(Key::LeftArrow) {
            return hecho(&|| self.saltar((self.donde() - 5.0).max(0.0)));
        }
        if t == " " {
            return hecho(&|| self.alternar());
        }
        false
    }

    pub fn enlazar_sonido(&self, v: &Ventana) {
        let a = A::get(v);
        a.on_play(|| app().alternar());
        a.on_siguiente(|| app().siguiente());
        a.on_anterior(|| app().anterior());
        a.on_aleatorio(|| app().aleatorio());
        a.on_repetir(|| app().repetir());
        a.on_saltar(|k| {
            let a = app();
            a.saltar(k * a.dura());
        });
        a.on_volumen(|x| app().volumen(x));
        a.on_mudo(|| {
            ajustes::poner("mudo", !ajustes::si("mudo"));
            app().volumen_cambia();
        });
        a.on_guardar(|| {
            let a = app();
            let u = a.cola.borrow().actual.as_ref().map(|p| p.uri());
            if let Some(u) = u {
                a.guardar(u, true);
            }
        });
        a.on_ver_album(|| {
            let a = app();
            let i = a.cola.borrow().actual.as_ref().map(|p| p.album.id.clone()).filter(|i| !i.is_empty());
            if let Some(i) = i {
                a.ir(Ruta::Album(i));
            }
        });
        a.on_ver_artista(|| {
            let a = app();
            let i = a.cola.borrow().actual.as_ref().and_then(|p| p.artistas.first().map(|x| x.id.clone())).filter(|i| !i.is_empty());
            if let Some(i) = i {
                a.ir(Ruta::Artista(i));
            }
        });
        a.on_ver_contexto(|| {
            let a = app();
            let r = Ruta::de_uri(&a.cola.borrow().contexto.uri);
            if let Some(r) = r {
                a.ir(r);
            }
        });
        a.on_menu_suena(|x, y| {
            let a = app();
            let p = a.cola.borrow().actual.clone();
            if let Some(p) = p {
                a.menu_pista(x, y, p, None);
            }
        });
        a.on_panel(|n| app().ver_panel(n));
        a.on_panel_ancho(|w| {
            app().e(|e| e.set_panel_ancho(w));
            ajustes::poner("panel_ancho", w as f64);
        });
        a.on_ver_panel(|px| {
            let a = app();
            let n = px.clamp(1, 1200) as u16;
            if a.son.px_panel.replace(n) != n || !a.e(|e| e.get_hay_foto_grande()) {
                a.foto_panel();
            }
        });
        a.on_ver_completa_foto(|px| {
            let a = app();
            a.son.px_completa.set(px.clamp(1, 1400) as u16);
            a.foto_completa();
        });
        a.on_ver_completa(|si| app().completa(si));
        a.on_ver_letra(|| {
            let a = app();
            if a.ruta() == Ruta::Letra {
                a.atras();
            } else {
                a.ir(Ruta::Letra);
            }
        });
        a.on_letra_ir(|i| {
            let a = app();
            let ms = a.son.letra.borrow().as_ref().and_then(|l| l.lineas.get(i as usize).map(|x| x.0));
            if let Some(ms) = ms {
                a.saltar(ms as f32 / 1000.0);
                if !a.sonando() {
                    a.alternar();
                }
            }
        });
        a.on_cola_tocar(|clase, i| {
            let a = app();
            let p = match clase {
                2 => a.cola.borrow_mut().ir_manual(i as usize),
                3 => {
                    // «A continuación» en el panel puede ser de la cola puesta a mano
                    let manual = !a.cola.borrow().manual.is_empty() && a.e(|e| e.get_panel()) == 1;
                    if manual { a.cola.borrow_mut().ir_manual(0) } else { a.cola.borrow_mut().ir(i as usize) }
                }
                4 => a.cola.borrow().oidas.get(i as usize).cloned(),
                _ => return a.alternar(),
            };
            match p {
                Some(p) if clase == 4 => a.poner_musica(vec![p.clone()], Some(0), Contexto { uri: p.uri(), nombre: p.nombre.clone() }, None),
                Some(p) => a.sonar(p, 0.0, false),
                None => {}
            }
        });
        a.on_cola_quitar(|i| {
            let a = app();
            let n = a.cola.borrow().manual.len();
            if (i as usize) < n {
                a.cola.borrow_mut().manual.remove(i as usize);
                a.cola_cambia();
            }
        });
        a.on_cola_mover(|i, d| {
            let a = app();
            let n = a.cola.borrow().manual.len() as i32;
            if i + d >= 0 && i + d < n {
                a.cola.borrow_mut().manual.swap(i as usize, (i + d) as usize);
                a.cola_cambia();
            }
        });
        a.on_cola_vaciar(|| {
            let a = app();
            a.cola.borrow_mut().manual.clear();
            a.cola_cambia();
        });
        a.on_cola_oidas(|si| {
            let a = app();
            a.e(|e| e.set_cola_oidas(si));
            a.pintar_cola();
        });
        a.on_cola_menu(|clase, i, x, y| {
            let a = app();
            let p = match clase {
                1 => a.cola.borrow().actual.clone(),
                2 => a.cola.borrow().manual.get(i as usize).cloned(),
                3 => a.cola.borrow().por_venir(60).get((i as usize).saturating_sub(1)).cloned(),
                _ => a.cola.borrow().oidas.get(i as usize).cloned(),
            };
            if let Some(p) = p {
                a.menu_pista(x, y, p, None);
            }
        });
        a.on_tecla(|t, ctrl, mayus, alt| app().tecla(&t, ctrl, mayus, alt));
        a.on_saltar_intro(|| {
            let a = app();
            a.e(|e| e.set_intro(false));
            a.ventana().invoke_enfocar();
        });
        a.on_cerrar(|| {
            app().apuntar();
            ajustes::guardar();
            let _ = slint::quit_event_loop();
        });
    }
}

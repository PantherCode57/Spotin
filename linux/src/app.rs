//! Lo que une la interfaz con todo lo demás: las pantallas, la biblioteca y los menús.
use crate::cola::{Cola, Contexto};
use crate::imagenes::{self, Forma};
use crate::red;
use crate::spotify::{self as s, Cosa, Fallo, Ficha, Pista, Seccion, Tipo};
use crate::texto;
use crate::{ajustes, sesion, A, Ajuste, Chip, Cuadro, Estante, Fila, FilaBib, Opcion, Tarjeta, Ventana, Vista, E, I, T};
use slint::{Color, ComponentHandle, Global, Image, Model, ModelRc, SharedString, VecModel, Weak};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Ruta {
    Inicio,
    Explorar,
    Buscar { texto: String, que: u8 },
    Lista(String),
    Album(String),
    Artista(String),
    Gustos,
    Categoria { uri: String, titulo: String, color: u32 },
    Seccion { uri: String, titulo: String },
    Discografia { id: String, nombre: String },
    Letra,
    Ajustes,
}

impl Ruta {
    pub fn de_cosa(c: &Cosa) -> Option<Ruta> {
        Some(match c.tipo {
            Tipo::Lista => Ruta::Lista(c.id.clone()),
            Tipo::Album => Ruta::Album(c.id.clone()),
            Tipo::Artista => Ruta::Artista(c.id.clone()),
            Tipo::Gustos => Ruta::Gustos,
            Tipo::Pista => Ruta::Album(c.pista.as_ref().map(|p| p.album.id.clone()).filter(|i| !i.is_empty())?),
        })
    }
    pub fn de_uri(u: &str) -> Option<Ruta> {
        if u == "spotify:collection:tracks" {
            return Some(Ruta::Gustos);
        }
        let mut p = u.split(':').skip(1);
        match (p.next()?, p.next()?) {
            ("playlist", i) => Some(Ruta::Lista(i.into())),
            ("album", i) => Some(Ruta::Album(i.into())),
            ("artist", i) => Some(Ruta::Artista(i.into())),
            _ => None,
        }
    }
    fn uri(&self) -> String {
        match self {
            Ruta::Lista(i) => format!("spotify:playlist:{i}"),
            Ruta::Album(i) => format!("spotify:album:{i}"),
            Ruta::Artista(i) => format!("spotify:artist:{i}"),
            Ruta::Gustos => "spotify:collection:tracks".into(),
            _ => String::new(),
        }
    }
}

struct Entrada {
    ruta: Ruta,
    alto: f32,
}

struct EstanteVivo {
    ids: Vec<usize>,
    modelo: Rc<VecModel<Tarjeta>>,
    todo: Option<Ruta>,
}

/// De dónde se piden más canciones de una lista.
#[derive(Clone, Debug, PartialEq)]
pub enum Origen {
    Lista(String),
    Album(String),
    Gustos,
    Busqueda(String),
}

pub fn pedir_mas(o: &Origen, desde: u32) -> Result<(Vec<Arc<Pista>>, u32), Fallo> {
    match o {
        Origen::Lista(i) => s::lista(i, desde).map(|f| (f.pistas, f.leidos)),
        Origen::Album(i) => s::album(i, desde).map(|f| (f.pistas, f.leidos)),
        Origen::Gustos => s::gustos(desde).map(|f| (f.pistas, f.leidos)),
        Origen::Busqueda(t) => s::buscar_pistas(t, desde).map(|p| (p.items, p.leidos)),
    }
}

#[derive(Default)]
struct PaginaViva {
    cosa: Cosa,
    origen: Option<Origen>,
    mia: bool,
    pistas: Vec<Arc<Pista>>,
    /// Las que se enseñan, ya ordenadas y filtradas.
    vistas: Vec<Arc<Pista>>,
    total: u32,
    leidos: u32,
    pidiendo: bool,
    orden: u8,
    busca: String,
    elegida: Option<usize>,
    /// En un artista, si se ven las diez populares o solo cinco.
    cortas: bool,
    de_album: bool,
    grupos: Vec<(String, Vec<Cosa>)>,
    grupo: usize,
    artista_id: String,
    /// Qué filas están dibujadas.
    ventana: (usize, usize),
    alto: (f32, f32),
}

pub type Hacer = Rc<dyn Fn()>;
pub enum Accion {
    Hacer(Hacer),
    Sub(Rc<dyn Fn() -> Vec<Entra>>),
    Raya,
}
pub struct Entra {
    pub texto: String,
    pub icono: Option<Image>,
    pub marcada: Option<bool>,
    pub apagada: bool,
    pub buscable: bool,
    pub accion: Accion,
}
pub fn op(texto: impl Into<String>, icono: Option<Image>, f: impl Fn() + 'static) -> Entra {
    Entra { texto: texto.into(), icono, marcada: None, apagada: false, buscable: false, accion: Accion::Hacer(Rc::new(f)) }
}
fn marcada(texto: impl Into<String>, si: bool, f: impl Fn() + 'static) -> Entra {
    Entra { marcada: Some(si), ..op(texto, None, f) }
}
fn sub(texto: impl Into<String>, icono: Option<Image>, f: impl Fn() -> Vec<Entra> + 'static) -> Entra {
    Entra { texto: texto.into(), icono, marcada: None, apagada: false, buscable: false, accion: Accion::Sub(Rc::new(f)) }
}
fn raya() -> Entra {
    Entra { texto: String::new(), icono: None, marcada: None, apagada: true, buscable: false, accion: Accion::Raya }
}

pub struct App {
    pub v: Weak<Ventana>,
    historia: RefCell<Vec<Entrada>>,
    lugar: Cell<usize>,
    turno: Cell<u64>,
    pub cosas: RefCell<Vec<Cosa>>,
    estantes: RefCell<Vec<EstanteVivo>>,
    rejilla: RefCell<Vec<usize>>,
    m_rejilla: Rc<VecModel<Tarjeta>>,
    rejilla_mas: RefCell<Option<(String, &'static str, u32, u32)>>, // texto, qué, leídos, total
    cuadros: RefCell<Vec<s::Categoria>>,
    pagina: RefCell<PaginaViva>,
    m_filas: Rc<VecModel<Fila>>,
    cab_url: RefCell<(String, String, Forma)>,
    pub cab_px: Cell<(u16, u16, u16)>,

    biblioteca: RefCell<Vec<Cosa>>,
    bib_vistas: RefCell<Vec<usize>>,
    bib_filtro: Cell<u8>,
    bib_busca: RefCell<String>,
    m_bib: Rc<VecModel<FilaBib>>,
    bib_alto: Cell<(f32, f32)>,
    bib_ventana: Cell<(usize, usize)>,

    guardados: RefCell<HashMap<String, bool>>,
    preguntando: RefCell<HashSet<String>>,

    pub cola: RefCell<Cola>,
    pub son: crate::sonar::Estado,

    menu: RefCell<Vec<Vec<Entra>>>,
    aviso_hacer: RefCell<Option<Hacer>>,
    aviso_reloj: slint::Timer,
    dialogo_hacer: RefCell<Option<Box<dyn FnOnce(Option<String>)>>>,
    buscar_reloj: slint::Timer,
    soltar_reloj: slint::Timer,
}

thread_local!(static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) });
pub fn app() -> Rc<App> {
    APP.with(|a| a.borrow().clone().expect("app"))
}

pub fn c(hex: u32) -> Color {
    Color::from_rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub fn modelo<X: Clone + 'static>(v: Vec<X>) -> ModelRc<X> {
    ModelRc::from(Rc::new(VecModel::from(v)))
}
fn chips(l: &[&str], elegido: Option<usize>) -> ModelRc<Chip> {
    modelo(l.iter().enumerate().map(|(i, t)| Chip { texto: (*t).into(), elegido: Some(i) == elegido }).collect())
}

pub const ACENTOS: &[(&str, &str, u32)] = &[
    ("original", "Verde", 0x1ed760),
    ("azul", "Azul", 0x618dff),
    ("lavanda", "Lavanda", 0xbaa6f6),
    ("morado", "Morado", 0xc27bff),
    ("cian", "Cian", 0x3cd3e6),
    ("amarillo", "Amarillo", 0xffc531),
    ("naranja", "Naranja", 0xef8f6b),
    ("rosa", "Rosa", 0xff7ab3),
    ("rojo", "Rojo", 0xff6b6d),
];
/// Ventana, paneles, lo que va encima y lo resaltado.
pub const FONDOS: &[(&str, &str, [u32; 4])] = &[
    ("original", "Como Spotify", [0x000000, 0x121212, 0x1f1f1f, 0x2a2a2a]),
    ("negro", "Negro puro", [0x000000, 0x000000, 0x161616, 0x222222]),
    ("grafito", "Grafito", [0x101013, 0x1b1b20, 0x27272d, 0x33333a]),
    ("azul_noche", "Azul noche", [0x050914, 0x0c1428, 0x172140, 0x212d52]),
    ("morado_noche", "Morado noche", [0x0a0612, 0x160e26, 0x22183a, 0x2e224b]),
    ("verde_noche", "Verde noche", [0x030a07, 0x0a1a13, 0x13291f, 0x1d372b]),
];
const ORDENES: [&str; 6] = ["Orden de la lista", "Título", "Artista", "Álbum", "Añadida recientemente", "Duración"];
const BIB_ORDENES: [(&str, &str); 4] = [("recientes", "Recientes"), ("anadidas", "Añadidas"), ("alfabetico", "Alfabético"), ("creador", "Creador")];
const QUE: [&str; 5] = ["Todo", "Canciones", "Artistas", "Álbumes", "Listas"];

impl App {
    pub fn crear(v: &Ventana) -> Rc<App> {
        let mut cola = Cola::nueva(sesion::ahora() ^ u64::from(std::process::id()) << 20);
        cola.aleatorio = ajustes::si("aleatorio");
        cola.repetir = crate::cola::Repetir::de(&ajustes::texto("repetir"));
        let a = Rc::new(App {
            v: v.as_weak(),
            historia: Default::default(),
            lugar: Cell::new(0),
            turno: Cell::new(0),
            cosas: Default::default(),
            estantes: Default::default(),
            rejilla: Default::default(),
            m_rejilla: Default::default(),
            rejilla_mas: Default::default(),
            cuadros: Default::default(),
            pagina: Default::default(),
            m_filas: Default::default(),
            cab_url: RefCell::new((String::new(), String::new(), Forma::Esquinas(4))),
            cab_px: Cell::new((232, 1000, 340)),
            biblioteca: Default::default(),
            bib_vistas: Default::default(),
            bib_filtro: Cell::new(0),
            bib_busca: Default::default(),
            m_bib: Default::default(),
            bib_alto: Cell::new((0.0, 600.0)),
            bib_ventana: Cell::new((0, 0)),
            guardados: Default::default(),
            preguntando: Default::default(),
            cola: RefCell::new(cola),
            son: Default::default(),
            menu: Default::default(),
            aviso_hacer: Default::default(),
            aviso_reloj: Default::default(),
            dialogo_hacer: Default::default(),
            buscar_reloj: Default::default(),
            soltar_reloj: Default::default(),
        });
        APP.with(|x| *x.borrow_mut() = Some(a.clone()));
        let e = E::get(v);
        e.set_filas(ModelRc::from(a.m_filas.clone()));
        e.set_rejilla(ModelRc::from(a.m_rejilla.clone()));
        e.set_bib(ModelRc::from(a.m_bib.clone()));
        e.set_bib_chips(chips(&["Listas", "Artistas", "Álbumes"], None));
        e.set_bib_cerrada(ajustes::si("bib_cerrada"));
        e.set_bib_ancho(ajustes::numero("bib_ancho") as f32);
        e.set_panel_ancho(ajustes::numero("panel_ancho") as f32);
        e.set_panel(if ajustes::si("panel") { 1 } else { 0 });
        e.set_bib_orden(BIB_ORDENES.iter().find(|o| o.0 == ajustes::texto("orden")).unwrap_or(&BIB_ORDENES[0]).1.into());
        a.apariencia();
        a.enlazar(v);
        a.enlazar_sonido(v);
        a
    }

    pub fn ventana(&self) -> Ventana {
        self.v.unwrap()
    }
    /// Hace algo con lo que se ve.
    pub fn e<X>(&self, f: impl FnOnce(E) -> X) -> X {
        let v = self.ventana();
        f(E::get(&v))
    }
    pub fn i<X>(&self, f: impl FnOnce(I) -> X) -> X {
        let v = self.ventana();
        f(I::get(&v))
    }

    pub fn apariencia(&self) {
        let v = self.ventana();
        let t = T::get(&v);
        let a = ACENTOS.iter().find(|x| x.0 == ajustes::texto("acento")).unwrap_or(&ACENTOS[0]);
        let f = FONDOS.iter().find(|x| x.0 == ajustes::texto("fondo")).unwrap_or(&FONDOS[0]);
        t.set_acento(c(a.2));
        t.set_fondo(c(f.2[0]));
        t.set_panel(c(f.2[1]));
        t.set_encima(c(f.2[2]));
        t.set_resalte(c(f.2[3]));
    }

    // ── Avisos, diálogos y menús ────────────────────────────────────────────

    pub fn aviso(&self, texto: &str) {
        self.aviso_con(texto, None)
    }
    pub fn aviso_con(&self, texto: &str, boton: Option<(&str, Hacer)>) {
        self.e(|e| {
            e.set_aviso(texto.into());
            e.set_aviso_boton(boton.as_ref().map(|b| b.0).unwrap_or("").into());
        });
        let rato = if boton.is_some() { 6500 } else { 4000 };
        *self.aviso_hacer.borrow_mut() = boton.map(|b| b.1);
        self.aviso_reloj.start(slint::TimerMode::SingleShot, Duration::from_millis(rato), || app().e(|e| e.set_aviso("".into())));
    }
    pub fn pedir_entrar(&self, texto: &str) {
        self.aviso_con(texto, Some(("Entrar", Rc::new(|| app().entrar()))));
    }

    pub fn dialogo(&self, titulo: &str, texto: &str, campo: Option<&str>, si: &str, hacer: impl FnOnce(Option<String>) + 'static) {
        *self.dialogo_hacer.borrow_mut() = Some(Box::new(hacer));
        self.e(|e| {
            e.set_dialogo_titulo(titulo.into());
            e.set_dialogo_texto(texto.into());
            e.set_dialogo_campo(campo.is_some());
            e.set_dialogo_valor(campo.unwrap_or("").into());
            e.set_dialogo_si(si.into());
            e.set_dialogo(true);
        });
    }

    pub fn menu(&self, x: f32, y: f32, l: Vec<Entra>) {
        if l.is_empty() {
            return;
        }
        *self.menu.borrow_mut() = vec![l];
        self.e(|e| {
            e.set_menu_x(x);
            e.set_menu_y(y);
        });
        self.pintar_menu("");
        self.e(|e| e.set_menu(true));
    }
    fn pintar_menu(&self, busca: &str) {
        let m = self.menu.borrow();
        let Some(l) = m.last() else { return };
        let busca = busca.to_lowercase();
        let hay_buscable = l.iter().any(|x| x.buscable);
        let filas = l
            .iter()
            .enumerate()
            .filter(|(_, x)| busca.is_empty() || !x.buscable || x.texto.to_lowercase().contains(&busca))
            .map(|(i, x)| Opcion {
                id: i as i32,
                texto: x.texto.as_str().into(),
                icono: x.icono.clone().unwrap_or_default(),
                hay_icono: x.icono.is_some(),
                raya: matches!(x.accion, Accion::Raya),
                sub: matches!(x.accion, Accion::Sub(_)),
                marcada: x.marcada.unwrap_or(false),
                apagada: x.apagada,
            })
            .collect();
        self.e(|e| {
            e.set_opciones(modelo(filas));
            e.set_menu_buscar(hay_buscable && l.len() > 8);
        });
    }
    fn elegir_opcion(&self, i: usize) {
        let que = {
            let m = self.menu.borrow();
            match m.last().and_then(|l| l.get(i)).map(|x| &x.accion) {
                Some(Accion::Hacer(f)) => Some(Ok(f.clone())),
                Some(Accion::Sub(f)) => Some(Err(f.clone())),
                _ => None,
            }
        };
        match que {
            Some(Ok(f)) => {
                self.cerrar_menu();
                f();
            }
            Some(Err(f)) => {
                // El submenú ocupa el sitio del menú, con una vuelta atrás
                let mut l = f();
                l.insert(0, op("Volver", Some(self.i(|i| i.get_atras())), || {
                    let a = app();
                    a.menu.borrow_mut().pop();
                    a.pintar_menu("");
                    a.e(|e| e.set_menu(true));
                }));
                l.insert(1, raya());
                self.menu.borrow_mut().push(l);
                self.pintar_menu("");
            }
            None => {}
        }
    }
    pub fn cerrar_menu(&self) {
        self.e(|e| e.set_menu(false));
        // Se vacía después: «Volver» todavía necesita lo que había debajo
        slint::Timer::single_shot(Duration::from_millis(1), || {
            let a = app();
            if !a.e(|e| e.get_menu()) {
                a.menu.borrow_mut().clear();
            }
        });
        self.ventana().invoke_enfocar();
    }

    // ── Ir de una pantalla a otra ───────────────────────────────────────────

    pub fn ruta(&self) -> Ruta {
        self.historia.borrow().get(self.lugar.get()).map(|x| x.ruta.clone()).unwrap_or(Ruta::Inicio)
    }
    fn apuntar_alto(&self) {
        let alto = self.e(|e| e.get_alto_centro());
        if let Some(x) = self.historia.borrow_mut().get_mut(self.lugar.get()) {
            x.alto = alto;
        }
    }
    pub fn ir(&self, r: Ruta) {
        if !self.historia.borrow().is_empty() && self.ruta() == r {
            return;
        }
        self.apuntar_alto();
        let mut h = self.historia.borrow_mut();
        let sustituye = matches!((h.get(self.lugar.get()).map(|x| &x.ruta), &r), (Some(Ruta::Buscar { .. }), Ruta::Buscar { .. }));
        if sustituye {
            h[self.lugar.get()] = Entrada { ruta: r, alto: 0.0 };
        } else {
            let n = self.lugar.get();
            if !h.is_empty() {
                h.truncate(n + 1);
            }
            h.push(Entrada { ruta: r, alto: 0.0 });
            if h.len() > 60 {
                h.remove(0);
            }
            self.lugar.set(h.len() - 1);
        }
        drop(h);
        // Fuera de la búsqueda, el espacio vuelve a ser pausar
        if !matches!(self.ruta(), Ruta::Buscar { .. } | Ruta::Explorar) {
            self.ventana().invoke_enfocar();
        }
        self.mostrar();
    }
    pub fn atras(&self) {
        if self.lugar.get() > 0 {
            self.apuntar_alto();
            self.lugar.set(self.lugar.get() - 1);
            self.mostrar();
        }
    }
    pub fn adelante(&self) {
        if self.lugar.get() + 1 < self.historia.borrow().len() {
            self.apuntar_alto();
            self.lugar.set(self.lugar.get() + 1);
            self.mostrar();
        }
    }

    /// Enseña la pantalla en la que se está; lo que haya que pedir, se pide.
    pub fn mostrar(&self) {
        let r = self.ruta();
        let t = self.turno.get() + 1;
        self.turno.set(t);
        let n = self.historia.borrow().len();
        self.e(|e| {
            e.set_hay_atras(self.lugar.get() > 0);
            e.set_hay_adelante(self.lugar.get() + 1 < n);
            e.set_en_inicio(r == Ruta::Inicio);
            e.set_en_explorar(r == Ruta::Explorar);
            e.set_fallo("".into());
            e.set_cargando(!matches!(r, Ruta::Letra | Ruta::Ajustes));
            let texto: SharedString = if let Ruta::Buscar { texto, .. } = &r { texto.as_str().into() } else { "".into() };
            if e.get_busqueda() != texto && !matches!(r, Ruta::Buscar { .. }) {
                e.set_busqueda(texto);
            }
            e.set_filtros(match &r {
                Ruta::Buscar { que, .. } => chips(&QUE, Some(*que as usize)),
                _ => modelo(vec![]),
            });
        });
        self.pintar_bib();
        self.soltar_luego();
        macro_rules! pide {
            ($hacer:expr, $luego:expr) => {{
                let luego = $luego;
                red::lanzar($hacer, move |x| {
                    let a = app();
                    if a.turno.get() != t {
                        return;
                    }
                    match x {
                        Ok(d) => {
                            a.vaciar();
                            luego(&a, d);
                            a.lista_ya();
                        }
                        Err(f) => a.fallo(f),
                    }
                });
            }};
        }
        match r {
            Ruta::Inicio => pide!(s::inicio, |a: &App, d: Vec<Seccion>| a.poner_inicio(d)),
            Ruta::Explorar => pide!(s::explorar, |a: &App, d| a.poner_cuadros(d)),
            Ruta::Buscar { texto, que: 0 } => {
                let q = texto.clone();
                pide!(move || s::buscar(&q), move |a: &App, d| a.poner_resultados(&texto, d))
            }
            Ruta::Buscar { texto, que: 1 } => {
                let q = texto.clone();
                pide!(move || s::buscar_pistas(&q, 0), move |a: &App, d: s::Pagina<Arc<Pista>>| a.poner_pistas(&texto, d))
            }
            Ruta::Buscar { texto, que } => {
                let q = texto.clone();
                let cual = ["artistas", "albumes", "listas"][(que as usize - 2).min(2)];
                pide!(move || s::buscar_cosas(cual, &q, 0), move |a: &App, d: s::Pagina<Cosa>| {
                    *a.rejilla_mas.borrow_mut() = Some((texto.clone(), cual, d.leidos, d.total));
                    a.poner_rejilla("", d.items, false);
                })
            }
            Ruta::Lista(id) => pide!(move || s::lista(&id, 0), |a: &App, f| a.poner_ficha(f)),
            Ruta::Album(id) => pide!(move || s::album(&id, 0), |a: &App, f| a.poner_ficha(f)),
            Ruta::Gustos => pide!(|| s::gustos(0), |a: &App, f| a.poner_ficha(f)),
            Ruta::Artista(id) => pide!(move || s::artista(&id), |a: &App, f| a.poner_artista(f)),
            Ruta::Categoria { uri, titulo, color } => pide!(move || s::categoria(&uri), move |a: &App, (tit, col, secs): (String, u32, Vec<Seccion>)| {
                a.poner_categoria(if tit.is_empty() { titulo.clone() } else { tit }, if col > 0 { col } else { color }, secs)
            }),
            Ruta::Seccion { uri, titulo } => pide!(move || s::seccion_inicio(&uri), move |a: &App, d: Seccion| {
                let tit = if d.titulo.is_empty() { titulo.clone() } else { d.titulo };
                a.poner_rejilla(&tit, d.items, false)
            }),
            Ruta::Discografia { id, nombre } => pide!(
                move || {
                    let mut todo = vec![];
                    let mut desde = 0;
                    loop {
                        let p = s::discografia(&id, desde)?;
                        desde += p.leidos;
                        todo.extend(p.items);
                        if p.leidos == 0 || desde >= p.total || desde >= 400 {
                            return Ok(todo);
                        }
                    }
                },
                move |a: &App, d: Vec<Cosa>| a.poner_rejilla(&format!("Discografía de {nombre}"), d, true)
            ),
            Ruta::Letra => {
                self.vaciar();
                self.e(|e| e.set_vista(Vista::Letra));
                self.poner_letra();
            }
            Ruta::Ajustes => {
                self.vaciar();
                self.pintar_ajustes();
                self.lista_ya();
            }
        }
    }

    /// Suelta lo que tenía la pantalla anterior.
    fn vaciar(&self) {
        self.cosas.borrow_mut().clear();
        self.estantes.borrow_mut().clear();
        self.rejilla.borrow_mut().clear();
        self.m_rejilla.set_vec(vec![]);
        *self.rejilla_mas.borrow_mut() = None;
        self.cuadros.borrow_mut().clear();
        let p = PaginaViva { cortas: true, ..Default::default() };
        *self.pagina.borrow_mut() = p;
        self.m_filas.set_vec(vec![]);
        *self.cab_url.borrow_mut() = (String::new(), String::new(), Forma::Esquinas(4));
        self.e(|e| {
            e.set_estantes(modelo(vec![]));
            e.set_atajos(modelo(vec![]));
            e.set_cuadros(modelo(vec![]));
            e.set_saludo("".into());
            e.set_titulo_grande(false);
            e.set_hay_mejor(false);
            e.set_mejor(Tarjeta::default());
            e.set_titulo_rejilla("".into());
            e.set_hay_cabecera(false);
            e.set_es_artista(false);
            e.set_cab_foto(Image::default());
            e.set_hay_cab_foto(false);
            e.set_cab_banda(Image::default());
            e.set_hay_cab_banda(false);
            e.set_cab_dueno_foto(Image::default());
            e.set_hay_cab_dueno_foto(false);
            e.set_cab_verificado(false);
            e.set_cab_desc("".into());
            e.set_cab_dueno("".into());
            e.set_cab_meta("".into());
            e.set_cab_buscar("".into());
            e.set_cab_orden(ORDENES[0].into());
            e.set_cab_gustos(false);
            e.set_cab_redonda(false);
            e.set_cab_suena(false);
            e.set_filas_total(0);
            e.set_filas_extra("".into());
            e.set_filas_album(false);
            e.set_filas_foto(false);
            e.set_filas_sin_cabeza(false);
            e.set_filas_sin_artista(false);
            e.set_filas_titulo("".into());
            e.set_filas_mas("".into());
            e.set_pie("".into());
            e.set_bio("".into());
            e.set_bio_foto(Image::default());
            e.set_hay_bio_foto(false);
            e.set_disco_chips(modelo(vec![]));
            e.set_ajustes(modelo(vec![]));
        });
    }

    fn lista_ya(&self) {
        let alto = self.historia.borrow().get(self.lugar.get()).map(|x| x.alto).unwrap_or(0.0);
        self.e(|e| {
            e.set_alto_centro(0.0);
            e.set_cargando(false);
        });
        if alto != 0.0 {
            // Cuando ya está dibujada, a la altura en que se dejó
            slint::Timer::single_shot(Duration::from_millis(30), move || app().e(|e| e.set_alto_centro(alto)));
        }
        self.marcar();
    }

    fn fallo(&self, f: Fallo) {
        self.vaciar();
        self.e(|e| {
            e.set_fallo(f.texto.as_str().into());
            e.set_fallo_boton(if f.estado == 401 { "Entrar" } else { "Reintentar" }.into());
            e.set_vista(Vista::Estantes);
            e.set_cargando(false);
        });
    }

    fn soltar_luego(&self) {
        self.soltar_reloj.start(slint::TimerMode::SingleShot, Duration::from_secs(4), red::soltar_memoria);
    }

    // ── Tarjetas ────────────────────────────────────────────────────────────

    fn tarjeta(&self, id: usize, co: &Cosa, con_ano: bool) -> Tarjeta {
        Tarjeta {
            id: id as i32,
            titulo: co.nombre.as_str().into(),
            detalle: co.debajo(con_ano).as_str().into(),
            redonda: co.tipo == Tipo::Artista,
            gustos: co.tipo == Tipo::Gustos,
            suena: self.suena_uri(&co.uri()),
            ..Default::default()
        }
    }

    fn registrar(&self, l: Vec<Cosa>, con_ano: bool) -> (Vec<usize>, Vec<Tarjeta>) {
        let mut cs = self.cosas.borrow_mut();
        l.into_iter()
            .map(|co| {
                let id = cs.len();
                let t = self.tarjeta(id, &co, con_ano);
                cs.push(co);
                (id, t)
            })
            .unzip()
    }

    fn poner_estantes(&self, l: Vec<(String, Vec<Cosa>, Option<Ruta>, bool)>) {
        let mut vivos = vec![];
        let mut m = vec![];
        for (titulo, items, todo, con_ano) in l.into_iter().filter(|x| !x.1.is_empty()) {
            let (ids, ts) = self.registrar(items, con_ano);
            let md = Rc::new(VecModel::from(ts));
            m.push(Estante { titulo: titulo.as_str().into(), todo: todo.is_some(), items: ModelRc::from(md.clone()) });
            vivos.push(EstanteVivo { ids, modelo: md, todo });
        }
        *self.estantes.borrow_mut() = vivos;
        self.e(|e| e.set_estantes(modelo(m)));
    }

    /// Las tarjetas que se ven de un estante; con -1, de la rejilla.
    fn ver_estante(&self, n: i32, desde: usize, hasta: usize, px: u16) {
        let (ids, md) = if n < 0 {
            (self.rejilla.borrow().clone(), self.m_rejilla.clone())
        } else {
            let es = self.estantes.borrow();
            let Some(x) = es.get(n as usize) else { return };
            (x.ids.clone(), x.modelo.clone())
        };
        let cs = self.cosas.borrow();
        let radio = (6.0 * imagenes::escala()).round() as u16;
        for i in desde..hasta.min(ids.len()) {
            let Some(co) = cs.get(ids[i]) else { continue };
            let forma = if co.tipo == Tipo::Artista { Forma::Circulo } else { Forma::Esquinas(radio) };
            let url = if px > 300 { &co.foto.grande } else { &co.foto.media };
            let md = md.clone();
            let id = ids[i] as i32;
            imagenes::pedir_px(url, px, forma, move |img| {
                if let Some(mut t) = md.row_data(i).filter(|t| t.id == id) {
                    t.foto = img.clone();
                    t.hay_foto = true;
                    md.set_row_data(i, t);
                }
            });
        }
        drop(cs);
        // Cerca del final de una búsqueda, se piden más
        if n < 0 && hasta + 12 > ids.len() {
            self.mas_rejilla();
        }
    }

    fn mas_rejilla(&self) {
        let Some((texto, que, leidos, total)) = self.rejilla_mas.borrow_mut().take() else { return };
        if leidos >= total || leidos >= 600 {
            return;
        }
        let t = self.turno.get();
        let q = texto.clone();
        red::lanzar(move || s::buscar_cosas(que, &q, leidos), move |r| {
            let a = app();
            let Ok(p) = r else { return };
            if a.turno.get() != t || p.leidos == 0 {
                return;
            }
            *a.rejilla_mas.borrow_mut() = Some((texto, que, leidos + p.leidos, total));
            let (ids, ts) = a.registrar(p.items, false);
            a.rejilla.borrow_mut().extend(ids);
            a.m_rejilla.extend(ts);
        });
    }

    fn poner_rejilla(&self, titulo: &str, l: Vec<Cosa>, con_ano: bool) {
        let vacia = l.is_empty();
        let (ids, ts) = self.registrar(l, con_ano);
        *self.rejilla.borrow_mut() = ids;
        self.m_rejilla.set_vec(ts);
        self.e(|e| {
            e.set_titulo_rejilla(titulo.into());
            e.set_vista(Vista::Rejilla);
            if vacia {
                e.set_fallo("No hay resultados".into());
                e.set_fallo_boton("".into());
            }
        });
    }

    fn ruta_seccion(x: &Seccion) -> Option<Ruta> {
        (x.uri.starts_with("spotify:section:") && x.total as usize > x.items.len()).then(|| Ruta::Seccion { uri: x.uri.clone(), titulo: x.titulo.clone() })
    }

    fn poner_inicio(&self, mut d: Vec<Seccion>) {
        let nombre = self.e(|e| e.get_cuenta());
        let saludo = match nombre.split(' ').next().filter(|n| !n.is_empty()) {
            Some(n) => format!("{}, {n}", texto::saludo()),
            None => texto::saludo().into(),
        };
        let atajos = d.iter().position(|x| x.atajos).map(|i| d.remove(i).items).unwrap_or_default();
        let primera = atajos.first().or(d.first().and_then(|x| x.items.first())).cloned();
        self.poner_estantes(d.into_iter().map(|x| (x.titulo.clone(), x.items.clone(), Self::ruta_seccion(&x), false)).collect());
        let (ids, ts) = self.registrar(atajos.into_iter().take(8).collect(), false);
        let md = Rc::new(VecModel::from(ts));
        self.e(|e| {
            e.set_saludo(saludo.as_str().into());
            e.set_atajos(ModelRc::from(md.clone()));
            e.set_vista(Vista::Estantes);
        });
        let cs = self.cosas.borrow();
        for (i, id) in ids.into_iter().enumerate() {
            let md = md.clone();
            imagenes::pedir(&cs[id].foto.chica, 48, Forma::Esquinas(0), move |img| {
                if let Some(mut t) = md.row_data(i) {
                    t.foto = img.clone();
                    t.hay_foto = true;
                    md.set_row_data(i, t);
                }
            });
        }
        drop(cs);
        if let Some(p) = primera {
            self.tenir(&p);
        }
    }

    /// El fondo de arriba coge el color de lo que se señala.
    fn tenir(&self, co: &Cosa) {
        if co.tipo == Tipo::Gustos {
            return self.e(|e| e.set_tinte(c(0x5038a0)));
        }
        let t = self.turno.get();
        imagenes::color(&co.foto.chica, move |x| {
            let a = app();
            if a.turno.get() == t {
                a.e(|e| e.set_tinte(c(x)))
            }
        });
    }

    fn poner_categoria(&self, titulo: String, color: u32, d: Vec<Seccion>) {
        self.poner_estantes(d.into_iter().map(|x| (x.titulo.clone(), x.items.clone(), Self::ruta_seccion(&x), false)).collect());
        self.e(|e| {
            e.set_saludo(titulo.as_str().into());
            e.set_titulo_grande(true);
            e.set_tinte(c(imagenes::ajustar(color)));
            e.set_vista(Vista::Estantes);
        });
    }

    fn poner_cuadros(&self, d: Vec<s::Categoria>) {
        let md = Rc::new(VecModel::from(
            d.iter().map(|x| Cuadro { titulo: x.titulo.as_str().into(), color: c(imagenes::ajustar(x.color)), ..Default::default() }).collect::<Vec<_>>(),
        ));
        for (i, x) in d.iter().enumerate() {
            let md = md.clone();
            imagenes::pedir(&x.foto, 96, Forma::Esquinas(4), move |img| {
                if let Some(mut t) = md.row_data(i) {
                    t.foto = img.clone();
                    t.hay_foto = true;
                    md.set_row_data(i, t);
                }
            });
        }
        *self.cuadros.borrow_mut() = d;
        let rec = ajustes::valor("recientes");
        let rec: Vec<Chip> = rec.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(|t| Chip { texto: t.into(), elegido: false }).collect()).unwrap_or_default();
        self.e(|e| {
            e.set_cuadros(ModelRc::from(md));
            e.set_recientes(modelo(rec));
            e.set_vista(Vista::Categorias);
        });
    }

    fn poner_resultados(&self, texto_: &str, r: s::Resultados) {
        if r.pistas.is_empty() && r.albumes.is_empty() && r.artistas.is_empty() && r.listas.is_empty() {
            self.e(|e| {
                e.set_fallo(format!("No hay resultados para «{texto_}»").into());
                e.set_fallo_boton("".into());
                e.set_vista(Vista::Estantes);
            });
            return;
        }
        let va = |q: u8| Some(Ruta::Buscar { texto: texto_.into(), que: q });
        self.poner_estantes(vec![
            ("Artistas".into(), r.artistas, va(2), false),
            ("Álbumes".into(), r.albumes, va(3), false),
            ("Listas".into(), r.listas, va(4), false),
        ]);
        let mejor = r.mejor.or_else(|| r.pistas.first().cloned().map(Cosa::de_pista));
        if let Some(m) = mejor {
            let clase = match m.tipo {
                Tipo::Artista => "Artista".to_string(),
                Tipo::Album => format!("{} • {}", m.clase_larga(), s::nombres(&m.artistas)),
                Tipo::Pista => format!("Canción • {}", s::nombres(&m.artistas)),
                _ => format!("Lista{}", if m.dueno.is_empty() { String::new() } else { format!(" • {}", m.dueno) }),
            };
            let forma = if m.tipo == Tipo::Artista { Forma::Circulo } else { Forma::Esquinas(4) };
            let url = m.foto.media.clone();
            let (_, ts) = self.registrar(vec![m], false);
            self.e(|e| {
                e.set_mejor(ts[0].clone());
                e.set_mejor_clase(clase.as_str().into());
                e.set_hay_mejor(true);
            });
            let t = self.turno.get();
            imagenes::pedir(&url, 92, forma, move |img| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| {
                        let mut m = e.get_mejor();
                        m.foto = img.clone();
                        m.hay_foto = true;
                        e.set_mejor(m)
                    })
                }
            });
        }
        {
            let mut p = self.pagina.borrow_mut();
            p.cosa = Cosa { nombre: format!("Búsqueda: {texto_}"), id: format!("busqueda:{texto_}"), ..Default::default() };
            p.vistas = r.pistas.clone();
            p.pistas = r.pistas;
        }
        self.filas_de(0, 4);
        self.e(|e| {
            e.set_filas_foto(true);
            e.set_vista(Vista::Estantes);
        });
    }

    fn poner_pistas(&self, texto_: &str, d: s::Pagina<Arc<Pista>>) {
        if d.items.is_empty() {
            self.e(|e| {
                e.set_fallo(format!("No hay resultados para «{texto_}»").into());
                e.set_fallo_boton("".into());
            });
        }
        {
            let mut p = self.pagina.borrow_mut();
            p.cosa = Cosa { nombre: format!("Búsqueda: {texto_}"), id: format!("busqueda:{texto_}"), ..Default::default() };
            p.origen = Some(Origen::Busqueda(texto_.into()));
            p.total = d.total.min(1000);
            p.leidos = d.leidos;
            p.vistas = d.items.clone();
            p.pistas = d.items;
        }
        self.e(|e| {
            e.set_filas_foto(true);
            e.set_filas_album(true);
            e.set_vista(Vista::Pagina);
        });
        self.rehacer_filas();
    }

    // ── Listas, álbumes y artistas ──────────────────────────────────────────

    fn talla(titulo: &str) -> f32 {
        match titulo.chars().count() {
            0..=12 => 96.0,
            13..=20 => 72.0,
            21..=34 => 48.0,
            _ => 32.0,
        }
    }

    fn poner_ficha(&self, f: Ficha) {
        let co = f.cosa.clone();
        let suma: u64 = f.pistas.iter().map(|p| p.ms as u64).sum();
        let entera = f.pistas.len() as u32 == f.total && f.total > 0;
        let dura = if entera { format!(", {}", texto::largo(suma)) } else { String::new() };
        let cuantas = texto::canciones(f.total as u64);
        let ano = f.fecha.get(..4).unwrap_or("").to_string();
        let (encima, dueno, meta) = match co.tipo {
            Tipo::Album => (co.clase_larga().to_string(), s::nombres(&co.artistas), if ano.is_empty() { format!("•  {cuantas}{dura}") } else { format!("•  {ano}  •  {cuantas}{dura}") }),
            Tipo::Gustos => ("Lista".into(), self.e(|e| e.get_cuenta()).to_string(), format!("•  {cuantas}")),
            _ => ("Lista".into(), co.dueno.clone(), if f.seguidores > 0 { format!("•  {} guardados  •  {cuantas}{dura}", texto::numero(f.seguidores)) } else { format!("•  {cuantas}{dura}") }),
        };
        let album = co.tipo == Tipo::Album;
        let mut pie = String::new();
        if album {
            let fecha = texto::fecha(&f.fecha);
            pie = [vec![fecha], f.copyright.clone()].concat().join("\n");
        }
        if album && !f.mas.is_empty() {
            let todo = co.artistas.first().map(|a| Ruta::Discografia { id: a.id.clone(), nombre: a.nombre.clone() });
            self.poner_estantes(vec![(format!("Más de {}", co.artistas.first().map(|a| a.nombre.as_str()).unwrap_or("")), f.mas.clone(), todo, true)]);
        }
        let uri = co.uri();
        {
            let mut p = self.pagina.borrow_mut();
            p.origen = Some(match co.tipo {
                Tipo::Album => Origen::Album(co.id.clone()),
                Tipo::Gustos => Origen::Gustos,
                _ => Origen::Lista(co.id.clone()),
            });
            p.mia = f.mia;
            p.total = f.total;
            p.leidos = f.leidos;
            p.de_album = album;
            p.vistas = f.pistas.clone();
            p.pistas = f.pistas;
            p.cosa = co.clone();
        }
        let forma = Forma::Esquinas(4);
        *self.cab_url.borrow_mut() = (co.foto.grande.clone(), String::new(), forma);
        self.e(|e| {
            e.set_hay_cabecera(true);
            e.set_cab_encima(encima.as_str().into());
            e.set_cab_titulo(co.nombre.as_str().into());
            e.set_cab_talla(Self::talla(&co.nombre));
            e.set_cab_desc(f.descripcion.as_str().into());
            e.set_cab_dueno(dueno.as_str().into());
            e.set_cab_meta(meta.as_str().into());
            e.set_cab_gustos(co.tipo == Tipo::Gustos);
            e.set_cab_guardable(co.tipo != Tipo::Gustos && !f.mia);
            e.set_cab_color(c(if co.tipo == Tipo::Gustos { 0x5038a0 } else if co.color > 0 { imagenes::ajustar(co.color) } else { 0x404040 }));
            e.set_filas_foto(!album);
            e.set_filas_album(!album);
            e.set_filas_extra(if album { "Reproducciones" } else if matches!(co.tipo, Tipo::Gustos | Tipo::Lista) { "Fecha en que se añadió" } else { "" }.into());
            e.set_pie(pie.as_str().into());
            e.set_vista(Vista::Pagina);
        });
        let t = self.turno.get();
        if !f.dueno_foto.is_empty() {
            imagenes::pedir(&f.dueno_foto, 24, Forma::Circulo, move |img| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| {
                        e.set_cab_dueno_foto(img.clone());
                        e.set_hay_cab_dueno_foto(true);
                    })
                }
            });
        }
        if co.color == 0 && co.tipo != Tipo::Gustos {
            imagenes::color(&co.foto.chica, move |x| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| e.set_cab_color(c(x)))
                }
            });
        }
        self.ver_cabecera();
        self.rehacer_filas();
        self.preguntar(vec![uri]);
    }

    /// Las fotos de la cabecera, del tamaño que toque.
    fn ver_cabecera(&self) {
        let (foto, banda, forma) = self.cab_url.borrow().clone();
        let (px, ancho, alto) = self.cab_px.get();
        let t = self.turno.get();
        let forma = match forma {
            Forma::Esquinas(r) => Forma::Esquinas((r as f32 * imagenes::escala()).round() as u16),
            otra => otra,
        };
        if !banda.is_empty() {
            imagenes::pedir_px(&banda, ancho.min(2000), Forma::Ancha(alto.min(900)), move |img| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| {
                        e.set_cab_banda(img.clone());
                        e.set_hay_cab_banda(true);
                    })
                }
            });
        } else if !foto.is_empty() {
            imagenes::pedir_px(&foto, px, forma, move |img| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| {
                        e.set_cab_foto(img.clone());
                        e.set_hay_cab_foto(true);
                    })
                }
            });
        }
    }

    fn poner_artista(&self, f: s::FichaArtista) {
        let co = f.cosa.clone();
        let grupos: Vec<(String, Vec<Cosa>)> =
            [("Lanzamientos populares", f.destacados), ("Álbumes", f.albumes), ("Sencillos y EP", f.sencillos), ("Recopilatorios", f.recopilatorios)]
                .into_iter()
                .filter(|g| !g.1.is_empty())
                .map(|g| (g.0.to_string(), g.1))
                .collect();
        {
            let mut p = self.pagina.borrow_mut();
            p.cosa = co.clone();
            p.artista_id = co.id.clone();
            p.pistas = f.populares.clone();
            p.vistas = f.populares.iter().take(5).cloned().collect();
            p.cortas = true;
            p.grupos = grupos;
        }
        self.pintar_disco(Some((f.parecidos, f.aparece)));
        *self.cab_url.borrow_mut() = (co.foto.grande.clone(), f.cabecera.clone(), Forma::Circulo);
        let mas = f.populares.len() > 5;
        self.e(|e| {
            e.set_hay_cabecera(true);
            e.set_es_artista(true);
            e.set_cab_redonda(true);
            e.set_cab_encima("".into());
            e.set_cab_verificado(f.verificado);
            e.set_cab_titulo(co.nombre.as_str().into());
            e.set_cab_talla(Self::talla(&co.nombre));
            e.set_cab_meta(if f.oyentes > 0 { format!("{} oyentes mensuales", texto::numero(f.oyentes)) } else { String::new() }.into());
            e.set_cab_guardable(true);
            e.set_cab_color(c(if co.color > 0 { imagenes::ajustar(co.color) } else { 0x404040 }));
            e.set_filas_foto(true);
            e.set_filas_sin_cabeza(true);
            e.set_filas_sin_artista(true);
            e.set_filas_extra("Reproducciones".into());
            e.set_filas_titulo(if f.populares.is_empty() { "" } else { "Populares" }.into());
            e.set_filas_mas(if mas { "Ver más" } else { "" }.into());
            e.set_bio(f.biografia.as_str().into());
            e.set_bio_titulo(format!("{} oyentes mensuales", texto::numero(f.oyentes)).into());
            e.set_vista(Vista::Pagina);
        });
        let t = self.turno.get();
        if !f.biografia.is_empty() {
            let ancho = (780.0 * imagenes::escala()) as u16;
            let alto = (400.0 * imagenes::escala()) as u16;
            imagenes::pedir_px(&co.foto.grande, ancho, Forma::Ancha(alto), move |img| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| {
                        e.set_bio_foto(img.clone());
                        e.set_hay_bio_foto(true);
                    })
                }
            });
        }
        if co.color == 0 {
            imagenes::color(&co.foto.chica, move |x| {
                let a = app();
                if a.turno.get() == t {
                    a.e(|e| e.set_cab_color(c(x)))
                }
            });
        }
        self.ver_cabecera();
        self.rehacer_filas();
        self.preguntar(vec![co.uri()]);
    }

    /// Los estantes de un artista; el primero cambia con las pastillas de la discografía.
    fn pintar_disco(&self, resto: Option<(Vec<Cosa>, Vec<Cosa>)>) {
        let (nombres, elegido, items, id, nombre) = {
            let p = self.pagina.borrow();
            (
                p.grupos.iter().map(|g| g.0.clone()).collect::<Vec<_>>(),
                p.grupo,
                p.grupos.get(p.grupo).map(|g| g.1.clone()).unwrap_or_default(),
                p.artista_id.clone(),
                p.cosa.nombre.clone(),
            )
        };
        if let Some((parecidos, aparece)) = resto {
            let todo = Some(Ruta::Discografia { id, nombre });
            self.poner_estantes(vec![
                ("Discografía".into(), items, todo, true),
                ("A los fans también les gusta".into(), parecidos, None, false),
                ("Aparece en".into(), aparece, None, true),
            ]);
        } else {
            let (ids, ts) = self.registrar(items, true);
            if let Some(x) = self.estantes.borrow_mut().first_mut() {
                x.ids = ids;
                x.modelo.set_vec(ts);
            }
            // El mismo estante con otras tarjetas: hay que pedir sus fotos
            let px = self.son.px_tarjeta.get();
            self.ver_estante(0, 0, 8, px);
        }
        let l: Vec<&str> = nombres.iter().map(|x| x.as_str()).collect();
        self.e(|e| e.set_disco_chips(chips(&l, Some(elegido))));
    }

    // ── Filas ───────────────────────────────────────────────────────────────

    fn fila(&self, p: &PaginaViva, i: usize) -> Fila {
        let x = &p.vistas[i];
        let num = if p.de_album && x.numero > 0 && p.orden == 0 && p.busca.is_empty() { x.numero as usize } else { i + 1 };
        let extra = if p.de_album || !p.artista_id.is_empty() {
            if x.reproducciones > 0 { texto::numero(x.reproducciones) } else { String::new() }
        } else {
            texto::hace(&x.fecha)
        };
        Fila {
            indice: i as i32,
            num: num.to_string().into(),
            titulo: x.nombre.as_str().into(),
            artistas: x.quienes().into(),
            album: x.album.nombre.as_str().into(),
            extra: extra.into(),
            tiempo: texto::tiempo(x.ms as u64).into(),
            foto: Image::default(),
            hay_foto: false,
            explicita: x.explicita,
            guardada: self.guardados.borrow().get(&x.uri()).copied().unwrap_or(false),
            suena: self.suena_pista(x, &p.cosa),
            elegida: p.elegida == Some(i),
            apagada: !x.sonable,
        }
    }

    /// Dibuja de nuevo, después de cambiar lo que se enseña.
    fn rehacer_filas(&self) {
        let (y, h) = {
            let mut p = self.pagina.borrow_mut();
            p.ventana = (0, 0);
            (p.alto.0, p.alto.1)
        };
        self.m_filas.set_vec(vec![]);
        let n = self.pagina.borrow().vistas.len();
        self.e(|e| e.set_filas_total(n as i32));
        self.centro_mover(y, if h > 0.0 { h } else { 900.0 });
    }

    /// Qué trozo de la lista se ve: solo esas filas existen.
    fn centro_mover(&self, y: f32, h: f32) {
        let (n, desde, hasta) = {
            let mut p = self.pagina.borrow_mut();
            p.alto = (y, h);
            let n = p.vistas.len();
            let d = ((y / 56.0).floor() - 5.0).max(0.0) as usize;
            let f = (((y + h) / 56.0).ceil() + 5.0).max(0.0) as usize;
            (n, d.min(n), f.min(n))
        };
        self.filas_de(desde, hasta);
        if hasta + 30 > n {
            self.mas_filas();
        }
    }

    fn filas_de(&self, desde: usize, hasta: usize) {
        let n = self.pagina.borrow().vistas.len();
        let (desde, hasta) = (desde.min(n), hasta.min(n));
        let antes = self.pagina.borrow().ventana;
        if antes == (desde, hasta) && self.m_filas.row_count() == hasta - desde {
            return;
        }
        let m = &self.m_filas;
        let solapa = antes.0 < hasta && desde < antes.1 && m.row_count() == antes.1 - antes.0;
        let mut nuevas: Vec<usize> = vec![];
        {
            let p = self.pagina.borrow();
            if solapa {
                for _ in antes.0..desde {
                    m.remove(0);
                }
                for _ in hasta..antes.1 {
                    m.remove(m.row_count() - 1);
                }
                for i in (desde..antes.0).rev() {
                    m.insert(0, self.fila(&p, i));
                    nuevas.push(i);
                }
                for i in antes.1.max(desde)..hasta {
                    m.push(self.fila(&p, i));
                    nuevas.push(i);
                }
            } else {
                m.set_vec((desde..hasta).map(|i| self.fila(&p, i)).collect::<Vec<_>>());
                nuevas.extend(desde..hasta);
            }
        }
        self.pagina.borrow_mut().ventana = (desde, hasta);
        let (fotos, uris) = {
            let p = self.pagina.borrow();
            let fotos: Vec<(usize, String, String)> = if p.de_album { vec![] } else { nuevas.iter().map(|i| (*i, p.vistas[*i].id.clone(), p.vistas[*i].foto.chica.clone())).collect() };
            (fotos, nuevas.iter().map(|i| p.vistas[*i].uri()).collect::<Vec<_>>())
        };
        let t = self.turno.get();
        for (i, id, url) in fotos {
            imagenes::pedir(&url, 40, Forma::Esquinas(4), move |img| {
                let a = app();
                if a.turno.get() != t || a.pagina.borrow().vistas.get(i).map(|x| x.id != id).unwrap_or(true) {
                    return;
                }
                a.con_fila(i, |f| {
                    f.foto = img.clone();
                    f.hay_foto = true;
                });
            });
        }
        self.preguntar(uris);
    }

    fn con_fila(&self, i: usize, f: impl FnOnce(&mut Fila)) {
        let d = self.pagina.borrow().ventana.0;
        if i < d {
            return;
        }
        if let Some(mut x) = self.m_filas.row_data(i - d) {
            f(&mut x);
            self.m_filas.set_row_data(i - d, x);
        }
    }

    fn mas_filas(&self) {
        let (o, leidos) = {
            let mut p = self.pagina.borrow_mut();
            if p.pidiendo || p.leidos >= p.total || p.origen.is_none() {
                return;
            }
            p.pidiendo = true;
            (p.origen.clone().unwrap(), p.leidos)
        };
        let t = self.turno.get();
        red::lanzar(move || pedir_mas(&o, leidos), move |r| {
            let a = app();
            if a.turno.get() != t {
                return;
            }
            let todas = {
                let mut p = a.pagina.borrow_mut();
                p.pidiendo = false;
                match r {
                    Ok((l, n)) if n > 0 => {
                        p.leidos += n;
                        p.pistas.extend(l);
                    }
                    _ => p.total = p.leidos,
                }
                p.orden != 0 || !p.busca.is_empty()
            };
            a.ordenar_filas();
            // Para ordenar o buscar hacen falta todas
            if todas {
                a.mas_filas();
            }
        });
    }

    fn ordenar_filas(&self) {
        let cambia = {
            let mut p = self.pagina.borrow_mut();
            let q = p.busca.trim().to_lowercase();
            let mut v: Vec<Arc<Pista>> = p
                .pistas
                .iter()
                .filter(|x| q.is_empty() || x.nombre.to_lowercase().contains(&q) || x.album.nombre.to_lowercase().contains(&q) || x.quienes().to_lowercase().contains(&q))
                .cloned()
                .collect();
            match p.orden {
                1 => v.sort_by_cached_key(|x| x.nombre.to_lowercase()),
                2 => v.sort_by_cached_key(|x| x.quienes().to_lowercase()),
                3 => v.sort_by_cached_key(|x| x.album.nombre.to_lowercase()),
                4 => v.sort_by(|a, b| b.fecha.cmp(&a.fecha)),
                5 => v.sort_by_key(|x| x.ms),
                _ => {}
            }
            let solo_crece = p.orden == 0 && q.is_empty() && v.len() >= p.vistas.len() && p.vistas.iter().zip(&v).all(|(a, b)| Arc::ptr_eq(a, b));
            if !solo_crece {
                p.elegida = None;
            }
            p.vistas = v;
            !solo_crece
        };
        if cambia {
            self.rehacer_filas();
        } else {
            let (n, alto) = {
                let p = self.pagina.borrow();
                (p.vistas.len(), p.alto)
            };
            self.e(|e| e.set_filas_total(n as i32));
            self.centro_mover(alto.0, alto.1);
        }
    }

    fn pista_de(&self, i: i32) -> Option<Arc<Pista>> {
        self.pagina.borrow().vistas.get(i as usize).cloned()
    }

    /// Toca la lista de la pantalla desde una fila; sin fila, desde donde toque.
    fn tocar_pagina(&self, i: Option<usize>) {
        let (lista, ctx, sigue) = {
            let p = self.pagina.borrow();
            let entera = p.orden == 0 && p.busca.is_empty();
            let lista = if entera { p.pistas.clone() } else { p.vistas.clone() };
            let sigue = if entera { p.origen.clone().filter(|_| p.leidos < p.total).map(|o| (o, p.leidos, p.total)) } else { None };
            (lista, Contexto { uri: self.uri_pagina(&p), nombre: p.cosa.nombre.clone() }, sigue)
        };
        self.poner_musica(lista, i, ctx, sigue);
    }
    fn uri_pagina(&self, p: &PaginaViva) -> String {
        if p.cosa.id.starts_with("busqueda:") { p.cosa.id.clone() } else { p.cosa.uri() }
    }
    fn fila_tocar(&self, i: usize) {
        let suena = {
            let p = self.pagina.borrow();
            p.vistas.get(i).map(|x| self.suena_pista(x, &p.cosa)).unwrap_or(false)
        };
        if suena {
            self.alternar();
        } else {
            self.tocar_pagina(Some(i));
        }
    }

    // ── Lo que está sonando, marcado por todas partes ───────────────────────

    fn suena_uri(&self, uri: &str) -> bool {
        let q = self.cola.borrow();
        !uri.is_empty() && q.actual.is_some() && q.contexto.uri == uri
    }
    fn suena_pista(&self, x: &Pista, donde: &Cosa) -> bool {
        let q = self.cola.borrow();
        let aqui = if donde.id.starts_with("busqueda:") { donde.id.clone() } else { donde.uri() };
        q.actual.as_ref().is_some_and(|a| a.id == x.id) && (q.contexto.uri.is_empty() || q.contexto.uri == aqui || q.de_manual)
    }

    pub fn marcar(&self) {
        {
            let p = self.pagina.borrow();
            let d = p.ventana.0;
            for k in 0..self.m_filas.row_count() {
                let (Some(mut f), Some(x)) = (self.m_filas.row_data(k), p.vistas.get(d + k)) else { continue };
                let s = self.suena_pista(x, &p.cosa);
                if f.suena != s {
                    f.suena = s;
                    self.m_filas.set_row_data(k, f);
                }
            }
            let s = !p.cosa.id.is_empty() && self.suena_uri(&self.uri_pagina(&p));
            self.e(|e| e.set_cab_suena(s));
        }
        let cs = self.cosas.borrow();
        let repasa = |m: &VecModel<Tarjeta>| {
            for k in 0..m.row_count() {
                let Some(mut t) = m.row_data(k) else { continue };
                let s = cs.get(t.id as usize).is_some_and(|x| self.suena_uri(&x.uri()));
                if t.suena != s {
                    t.suena = s;
                    m.set_row_data(k, t);
                }
            }
        };
        for x in self.estantes.borrow().iter() {
            repasa(&x.modelo);
        }
        repasa(&self.m_rejilla);
        self.e(|e| {
            if let Some(m) = e.get_atajos().as_any().downcast_ref::<VecModel<Tarjeta>>() {
                repasa(m);
            }
            if e.get_hay_mejor() {
                let mut m = e.get_mejor();
                let s = cs.get(m.id as usize).is_some_and(|x| self.suena_uri(&x.uri()));
                if m.suena != s {
                    m.suena = s;
                    e.set_mejor(m);
                }
            }
        });
        drop(cs);
        let (d, _) = self.bib_ventana.get();
        for k in 0..self.m_bib.row_count() {
            let Some(mut f) = self.m_bib.row_data(k) else { continue };
            let s = self.bib_vistas.borrow().get(d + k).and_then(|i| self.biblioteca.borrow().get(*i).map(|x| self.suena_uri(&x.uri()))).unwrap_or(false);
            if f.suena != s {
                f.suena = s;
                self.m_bib.set_row_data(k, f);
            }
        }
    }

    // ── Lo guardado ─────────────────────────────────────────────────────────

    pub fn guardado(&self, uri: &str) -> bool {
        self.guardados.borrow().get(uri).copied().unwrap_or(false)
    }

    pub fn preguntar(&self, uris: Vec<String>) {
        if !sesion::con_cuenta() {
            return;
        }
        let nuevas: Vec<String> = {
            let g = self.guardados.borrow();
            let mut p = self.preguntando.borrow_mut();
            uris.into_iter().filter(|u| !u.is_empty() && !g.contains_key(u) && p.insert(u.clone())).collect()
        };
        if nuevas.is_empty() {
            return;
        }
        let v = nuevas.clone();
        red::lanzar(move || s::guardados(&v), move |r| {
            let a = app();
            for u in &nuevas {
                a.preguntando.borrow_mut().remove(u);
            }
            if let Ok(l) = r {
                for (u, si) in l {
                    a.anotar(&u, si);
                }
            }
        });
    }

    pub fn anotar(&self, uri: &str, si: bool) {
        self.guardados.borrow_mut().insert(uri.into(), si);
        {
            let p = self.pagina.borrow();
            let d = p.ventana.0;
            for k in 0..self.m_filas.row_count() {
                let (Some(mut f), Some(x)) = (self.m_filas.row_data(k), p.vistas.get(d + k)) else { continue };
                if x.uri() == uri && f.guardada != si {
                    f.guardada = si;
                    self.m_filas.set_row_data(k, f);
                }
            }
            if !p.cosa.id.is_empty() && p.cosa.uri() == uri {
                self.e(|e| e.set_cab_guardada(si));
            }
        }
        if self.cola.borrow().actual.as_ref().is_some_and(|a| a.uri() == uri) {
            self.e(|e| e.set_guardada(si));
        }
    }

    pub fn guardar(&self, uri: String, cancion: bool) {
        if !sesion::con_cuenta() {
            return self.pedir_entrar("Entra en Spotify para guardar música");
        }
        let si = !self.guardado(&uri);
        self.anotar(&uri, si);
        let u = uri.clone();
        red::lanzar(move || s::guardar(&u, si), move |r| {
            let a = app();
            match r {
                Ok(()) => {
                    let donde = if cancion { "Canciones que te gustan" } else { "Tu biblioteca" };
                    a.aviso(&if si { format!("Añadido a {donde}") } else { format!("Eliminado de {donde}") });
                    if !cancion {
                        a.cargar_biblioteca();
                    }
                }
                Err(f) => {
                    a.anotar(&uri, !si);
                    a.aviso(&f.texto);
                }
            }
        });
    }

    // ── Biblioteca ──────────────────────────────────────────────────────────

    pub fn cargar_biblioteca(&self) {
        if !self.e(|e| e.get_dentro()) {
            self.biblioteca.borrow_mut().clear();
            self.e(|e| e.set_bib_estado(0));
            return self.pintar_bib();
        }
        if self.biblioteca.borrow().is_empty() {
            self.e(|e| e.set_bib_estado(1));
        }
        red::lanzar(
            || {
                let mut todo = vec![];
                let mut desde = 0;
                loop {
                    let p = s::biblioteca(desde)?;
                    desde += p.leidos;
                    todo.extend(p.items);
                    if p.leidos == 0 || desde >= p.total || desde >= 2000 {
                        return Ok::<_, Fallo>(todo);
                    }
                }
            },
            |r| app().biblioteca_llega(r),
        );
    }

    pub fn biblioteca_llega(&self, r: Result<Vec<Cosa>, Fallo>) {
        match r {
            Ok(mut l) => {
                if !l.iter().any(|x| x.tipo == Tipo::Gustos) {
                    l.insert(0, Cosa::gustos());
                }
                for x in &l {
                    if x.tipo != Tipo::Gustos {
                        self.guardados.borrow_mut().insert(x.uri(), true);
                    }
                }
                *self.biblioteca.borrow_mut() = l;
                self.e(|e| e.set_bib_estado(2));
            }
            Err(f) if self.biblioteca.borrow().is_empty() => self.e(|e| {
                e.set_bib_error(f.texto.as_str().into());
                e.set_bib_estado(3);
            }),
            Err(_) => {}
        }
        self.filtrar_bib();
    }

    fn bib_detalle(x: &Cosa) -> String {
        match x.tipo {
            Tipo::Gustos if x.cuantas > 0 => format!("Lista • {}", texto::canciones(x.cuantas as u64)),
            Tipo::Gustos => "Lista".into(),
            Tipo::Artista => "Artista".into(),
            Tipo::Album => [x.clase_larga().to_string(), s::nombres(&x.artistas)].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" • "),
            _ => ["Lista".to_string(), x.dueno.clone()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" • "),
        }
    }

    fn filtrar_bib(&self) {
        let q = self.bib_busca.borrow().trim().to_lowercase();
        let f = self.bib_filtro.get();
        let l = self.biblioteca.borrow();
        let mut v: Vec<usize> = (0..l.len())
            .filter(|i| match f {
                1 => matches!(l[*i].tipo, Tipo::Lista | Tipo::Gustos),
                2 => l[*i].tipo == Tipo::Artista,
                3 => l[*i].tipo == Tipo::Album,
                _ => true,
            })
            .filter(|i| q.is_empty() || l[*i].nombre.to_lowercase().contains(&q) || Self::bib_detalle(&l[*i]).to_lowercase().contains(&q))
            .collect();
        match ajustes::texto("orden").as_str() {
            "anadidas" => v.sort_by(|a, b| l[*b].anadido.cmp(&l[*a].anadido)),
            "alfabetico" => v.sort_by_cached_key(|i| l[*i].nombre.to_lowercase()),
            "creador" => v.sort_by_cached_key(|i| {
                let x = &l[*i];
                if !x.dueno.is_empty() { x.dueno.to_lowercase() } else { x.artistas.first().map(|a| a.nombre.to_lowercase()).unwrap_or_else(|| x.nombre.to_lowercase()) }
            }),
            _ => {}
        }
        v.sort_by_key(|i| !l[*i].fijado);
        drop(l);
        *self.bib_vistas.borrow_mut() = v;
        self.pintar_bib();
    }

    fn pintar_bib(&self) {
        let n = self.bib_vistas.borrow().len();
        self.e(|e| e.set_bib_total(n as i32));
        self.bib_ventana.set((0, 0));
        self.m_bib.set_vec(vec![]);
        let (y, h) = self.bib_alto.get();
        self.bib_mover(y, h);
    }

    fn bib_mover(&self, y: f32, h: f32) {
        self.bib_alto.set((y, h));
        let v = self.bib_vistas.borrow();
        let n = v.len();
        let d = (((y / 64.0).floor() - 3.0).max(0.0) as usize).min(n);
        let f = ((((y + h) / 64.0).ceil() + 3.0).max(0.0) as usize).min(n);
        if self.bib_ventana.get() == (d, f) && self.m_bib.row_count() == f - d {
            return;
        }
        let aqui = self.ruta().uri();
        let l = self.biblioteca.borrow();
        let antes = self.bib_ventana.get();
        let filas: Vec<FilaBib> = (d..f)
            .map(|i| {
                if i >= antes.0 && i < antes.1 {
                    if let Some(x) = self.m_bib.row_data(i - antes.0) {
                        return x;
                    }
                }
                let x = &l[v[i]];
                FilaBib {
                    indice: i as i32,
                    titulo: x.nombre.as_str().into(),
                    detalle: Self::bib_detalle(x).into(),
                    redonda: x.tipo == Tipo::Artista,
                    gustos: x.tipo == Tipo::Gustos,
                    fijado: x.fijado,
                    aqui: x.uri() == aqui,
                    suena: self.suena_uri(&x.uri()),
                    ..Default::default()
                }
            })
            .collect();
        self.m_bib.set_vec(filas);
        self.bib_ventana.set((d, f));
        for i in d..f {
            let x = &l[v[i]];
            let forma = if x.tipo == Tipo::Artista { Forma::Circulo } else { Forma::Esquinas(4) };
            let uri = x.uri();
            imagenes::pedir(&x.foto.chica, 48, forma, move |img| {
                let a = app();
                let (d, f) = a.bib_ventana.get();
                let sigue = i >= d && i < f && a.bib_vistas.borrow().get(i).and_then(|k| a.biblioteca.borrow().get(*k).map(|x| x.uri() == uri)).unwrap_or(false);
                if let (true, Some(mut x)) = (sigue, a.m_bib.row_data(i.saturating_sub(d))) {
                    if !x.hay_foto {
                        x.foto = img.clone();
                        x.hay_foto = true;
                        a.m_bib.set_row_data(i - d, x);
                    }
                }
            });
        }
    }

    fn de_bib(&self, i: i32) -> Option<Cosa> {
        let k = *self.bib_vistas.borrow().get(i as usize)?;
        self.biblioteca.borrow().get(k).cloned()
    }

    // ── Cuenta ──────────────────────────────────────────────────────────────

    /// Mira si hay alguien dentro, y quién.
    pub fn mirar_cuenta(&self, saludar: bool) {
        red::lanzar(s::yo, move |r| {
            let a = app();
            let y = match r {
                Ok(y) => y,
                Err(f) => {
                    if saludar {
                        a.aviso(&f.texto);
                    }
                    return;
                }
            };
            a.cuenta_es(y, saludar);
        });
    }

    pub fn cuenta_es(&self, y: Option<s::Yo>, saludar: bool) {
        let nombre = y.as_ref().map(|y| y.nombre.clone()).unwrap_or_default();
        self.e(|e| {
            e.set_dentro(y.is_some());
            e.set_cuenta(nombre.as_str().into());
            e.set_inicial(nombre.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default().into());
            e.set_hay_cuenta_foto(false);
        });
        if let Some(y) = &y {
            imagenes::pedir(&y.foto, 32, Forma::Circulo, |img| {
                app().e(|e| {
                    e.set_cuenta_foto(img.clone());
                    e.set_hay_cuenta_foto(true);
                })
            });
            if saludar {
                self.aviso(&format!("Hola, {}", y.nombre.split(' ').next().unwrap_or("")));
            }
        }
        self.cargar_biblioteca();
        // El saludo y los accesos rápidos dependen de quién seas
        if matches!(self.ruta(), Ruta::Inicio | Ruta::Gustos | Ruta::Ajustes) && (y.is_some() || saludar) {
            self.mostrar();
        }
        self.repasar_guardada();
    }

    pub fn entrar(&self) {
        self.aviso("Abriendo la página de Spotify…");
        red::lanzar(sesion::entrar, |r| {
            let a = app();
            match r {
                Ok(true) => {
                    a.guardados.borrow_mut().clear();
                    a.mirar_cuenta(true)
                }
                Ok(false) => a.e(|e| e.set_aviso("".into())),
                Err(t) => a.aviso(&t),
            }
        });
    }

    fn salir_cuenta(&self) {
        self.dialogo("¿Salir de la cuenta?", "Spotin olvidará tu cuenta de Spotify en este ordenador. La música seguirá sonando.", None, "Salir", |r| {
            if r.is_some() {
                red::lanzar(sesion::salir, |r| {
                    let a = app();
                    if let Err(t) = r {
                        return a.aviso(&t);
                    }
                    a.guardados.borrow_mut().clear();
                    a.cuenta_es(None, true);
                });
            }
        });
    }

    // ── Ajustes ─────────────────────────────────────────────────────────────

    pub fn pintar_ajustes(&self) {
        let dentro = self.e(|e| e.get_dentro());
        let nombre = self.e(|e| e.get_cuenta()).to_string();
        let sec = |t: &str| Ajuste { clase: 0, titulo: t.into(), ..Default::default() };
        let sw = |k: &str, t: &str, d: &str| Ajuste { clase: 2, clave: k.into(), titulo: t.into(), detalle: d.into(), si: ajustes::si(k), ..Default::default() };
        let fundido = ajustes::numero("fundido");
        let calidad = if ajustes::texto("calidad") == "baja" { "Baja" } else { "Alta" };
        let l = vec![
            sec("Cuenta"),
            if dentro {
                Ajuste { clase: 6, clave: "salir".into(), titulo: nombre.as_str().into(), detalle: "Tu cuenta de Spotify. La contraseña solo la ve la página de Spotify.".into(), valor_texto: "Salir".into(), si: true, ..Default::default() }
            } else {
                Ajuste { clase: 6, clave: "entrar".into(), titulo: "No has entrado".into(), detalle: "Entra en Spotify para ver tu biblioteca y guardar música.".into(), valor_texto: "Entrar".into(), ..Default::default() }
            },
            sec("Sonido"),
            Ajuste { clase: 3, clave: "calidad".into(), titulo: "Calidad".into(), detalle: "La música sale de YouTube Music: «Alta» es AAC a unos 130 kbps.".into(), valor_texto: calidad.into(), ..Default::default() },
            sw("normalizar", "Igualar el volumen", "Baja las canciones que suenan más alto que las demás."),
            Ajuste { clase: 4, clave: "fundido".into(), titulo: "Fundido entre canciones".into(), detalle: "Una canción se va mientras entra la siguiente.".into(), valor: (fundido / 12.0) as f32, valor_texto: if fundido < 0.5 { "No".into() } else { format!("{fundido:.0} s").into() }, ..Default::default() },
            sw("seguir", "Seguir sonando", "Al acabar una lista, sigue con canciones parecidas."),
            sec("Apariencia"),
            Ajuste { clase: 5, clave: "acento".into(), titulo: "Color".into(), colores: modelo(ACENTOS.iter().map(|x| c(x.2)).collect()), cual: ACENTOS.iter().position(|x| x.0 == ajustes::texto("acento")).unwrap_or(0) as i32, ..Default::default() },
            Ajuste { clase: 5, clave: "fondo".into(), titulo: "Fondo".into(), colores: modelo(FONDOS.iter().map(|x| c(x.2[2])).collect()), cual: FONDOS.iter().position(|x| x.0 == ajustes::texto("fondo")).unwrap_or(0) as i32, ..Default::default() },
            sec("Arranque"),
            sw("intro", "Créditos al abrir", "La presentación de Spotin. Cualquier tecla la salta."),
            sec("Teclado"),
            Ajuste {
                clase: 1,
                detalle: "Espacio: reproducir o pausar.   Ctrl + flechas: anterior, siguiente y volumen.   Mayús + flechas: saltar 5 segundos.   Ctrl + K: buscar.   Ctrl + S: aleatorio.   Ctrl + R: repetir.   Alt + flechas: atrás y adelante.   F11: pantalla completa.".into(),
                ..Default::default()
            },
            sec("Acerca de"),
            Ajuste { clase: 1, detalle: format!("Spotin {} para Linux. Es una versión de Spotui, de H4zh4n, con licencia GPL-3.0. No es de Spotify ni de YouTube.", env!("CARGO_PKG_VERSION")).into(), ..Default::default() },
        ];
        self.e(|e| {
            e.set_ajustes(modelo(l));
            e.set_vista(Vista::Ajustes);
        });
    }

    fn cambia_ajuste(&self, clave: &str) {
        match clave {
            "acento" | "fondo" => self.apariencia(),
            "normalizar" => crate::audio::normalizar(ajustes::si("normalizar")),
            "fundido" => crate::audio::fundido(ajustes::numero("fundido") as f32),
            "calidad" => self.olvidar_preparada(),
            _ => {}
        }
        ajustes::guardar();
        if self.ruta() == Ruta::Ajustes {
            self.pintar_ajustes();
        }
    }

    // ── Menús ───────────────────────────────────────────────────────────────

    /// Las listas en las que se puede meter música: las propias primero.
    fn mis_listas(&self) -> Vec<Cosa> {
        let yo = self.e(|e| e.get_cuenta()).to_string();
        let mut l: Vec<Cosa> = self.biblioteca.borrow().iter().filter(|x| x.tipo == Tipo::Lista).cloned().collect();
        l.sort_by_key(|x| x.dueno != yo);
        l
    }

    fn sub_listas(&self, pistas: Vec<Arc<Pista>>) -> Vec<Entra> {
        if !sesion::con_cuenta() {
            return vec![op("Entrar en Spotify", Some(self.i(|i| i.get_persona())), || app().entrar())];
        }
        let uris: Vec<String> = pistas.iter().map(|p| p.uri()).collect();
        let nombre = pistas.first().map(|p| p.nombre.clone()).unwrap_or_default();
        let u2 = uris.clone();
        let mut v = vec![op("Nueva lista", Some(self.i(|i| i.get_mas())), move || app().nueva_lista(&nombre, u2.clone())), raya()];
        for l in self.mis_listas() {
            let uris = uris.clone();
            let (id, n) = (l.id.clone(), l.nombre.clone());
            v.push(Entra { buscable: true, ..op(l.nombre, None, move || app().meter(&id, &n, uris.clone())) });
        }
        v
    }

    fn meter(&self, id: &str, nombre: &str, uris: Vec<String>) {
        let (i, n) = (id.to_string(), nombre.to_string());
        let j = i.clone();
        red::lanzar(move || s::anadir_a_lista(&i, &uris), move |r| {
            let a = app();
            match r {
                Ok(()) => {
                    a.aviso(&format!("Añadido a {n}"));
                    if a.ruta() == Ruta::Lista(j) {
                        a.mostrar();
                    }
                }
                Err(f) => a.aviso(&f.texto),
            }
        });
    }

    pub fn nueva_lista(&self, propuesta: &str, uris: Vec<String>) {
        if !sesion::con_cuenta() {
            return self.pedir_entrar("Entra en Spotify para crear listas");
        }
        let propuesta = if propuesta.is_empty() { "Mi lista" } else { propuesta };
        self.dialogo("Crear una lista", "", Some(propuesta), "Crear", move |r| {
            let Some(n) = r.filter(|n| !n.trim().is_empty()) else { return };
            red::lanzar(
                move || {
                    let id = s::crear_lista(n.trim())?;
                    if !uris.is_empty() {
                        s::anadir_a_lista(&id, &uris)?;
                    }
                    Ok::<_, Fallo>((id, n, uris.is_empty()))
                },
                |r| {
                    let a = app();
                    match r {
                        Ok((id, n, vacia)) => {
                            a.cargar_biblioteca();
                            if vacia {
                                a.ir(Ruta::Lista(id));
                            } else {
                                a.aviso(&format!("Añadido a {n}"));
                            }
                        }
                        Err(f) => a.aviso(&f.texto),
                    }
                },
            );
        });
    }

    fn copiar(&self, uri: &str) {
        let t = format!("https://open.spotify.com/{}", uri.split(':').skip(1).collect::<Vec<_>>().join("/"));
        if crate::copiar(&self.ventana(), &t) {
            self.aviso("Enlace copiado");
        } else {
            self.aviso("No se ha podido copiar el enlace");
        }
    }

    /// [de]: la lista propia en la que está, para poder quitarla de ella.
    pub fn menu_pista(&self, x: f32, y: f32, p: Arc<Pista>, de: Option<(String, String)>) {
        let ic = |f: fn(&I) -> Image| Some(self.i(|i| f(&i)));
        let mut l = vec![];
        let q = p.clone();
        l.push(sub("Añadir a una lista", ic(|i| i.get_mas()), move || app().sub_listas(vec![q.clone()])));
        if let Some((id, nombre)) = de.filter(|_| !p.uid.is_empty()) {
            let uid = p.uid.clone();
            l.push(op("Quitar de esta lista", ic(|i| i.get_basura()), move || {
                let (id, uid, nombre) = (id.clone(), uid.clone(), nombre.clone());
                let ruta = Ruta::Lista(id.clone());
                red::lanzar(move || s::quitar_de_lista(&id, &uid), move |r| {
                    let a = app();
                    match r {
                        Ok(()) => {
                            a.aviso(&format!("Quitada de {nombre}"));
                            if a.ruta() == ruta {
                                a.mostrar();
                            }
                        }
                        Err(f) => a.aviso(&f.texto),
                    }
                });
            }));
        }
        let uri = p.uri();
        let si = self.guardado(&uri);
        l.push(op(
            if si { "Quitar de Canciones que te gustan" } else { "Guardar en Canciones que te gustan" },
            if si { ic(|i| i.get_guardado()) } else { ic(|i| i.get_guardar()) },
            move || app().guardar(uri.clone(), true),
        ));
        let q = p.clone();
        l.push(op("Añadir a la cola", ic(|i| i.get_encolar()), move || app().encolar(vec![q.clone()])));
        l.push(raya());
        let q = p.clone();
        l.push(op("Ir a la radio de la canción", ic(|i| i.get_radio()), move || app().radio(q.clone())));
        let quienes: Vec<_> = p.artistas.iter().filter(|a| !a.id.is_empty()).cloned().collect();
        match &quienes[..] {
            [] => {}
            [uno] => {
                let id = uno.id.clone();
                l.push(op("Ir al artista", ic(|i| i.get_persona()), move || app().ir(Ruta::Artista(id.clone()))));
            }
            _ => l.push(sub("Ir al artista", ic(|i| i.get_persona()), move || {
                quienes.iter().map(|a| { let id = a.id.clone(); op(a.nombre.clone(), None, move || app().ir(Ruta::Artista(id.clone()))) }).collect()
            })),
        }
        if !p.album.id.is_empty() {
            let id = p.album.id.clone();
            l.push(op("Ir al álbum", ic(|i| i.get_disco()), move || app().ir(Ruta::Album(id.clone()))));
        }
        l.push(raya());
        let uri = p.uri();
        l.push(op("Copiar el enlace de la canción", ic(|i| i.get_enlace()), move || app().copiar(&uri)));
        self.menu(x, y, l);
    }

    pub fn menu_cosa(&self, x: f32, y: f32, co: Cosa) {
        if let Some(p) = co.pista.clone() {
            return self.menu_pista(x, y, p, None);
        }
        let ic = |f: fn(&I) -> Image| Some(self.i(|i| f(&i)));
        let uri = co.uri();
        let mut l = vec![];
        if co.tipo != Tipo::Artista {
            let q = co.clone();
            l.push(op("Añadir a la cola", ic(|i| i.get_encolar()), move || app().encolar_cosa(&q)));
        }
        if co.tipo != Tipo::Gustos {
            let si = self.guardado(&uri);
            let t = match (co.tipo == Tipo::Artista, si) {
                (true, true) => "Dejar de seguir",
                (true, false) => "Seguir",
                (false, true) => "Eliminar de Tu biblioteca",
                _ => "Guardar en Tu biblioteca",
            };
            let u = uri.clone();
            l.push(op(t, if si { ic(|i| i.get_guardado()) } else { ic(|i| i.get_guardar()) }, move || app().guardar(u.clone(), false)));
        }
        if co.tipo == Tipo::Album {
            if let Some(a) = co.artistas.first().filter(|a| !a.id.is_empty()).cloned() {
                l.push(op("Ir al artista", ic(|i| i.get_persona()), move || app().ir(Ruta::Artista(a.id.clone()))));
            }
        }
        if co.tipo != Tipo::Gustos {
            l.push(raya());
            let t = match co.tipo {
                Tipo::Album => "Copiar el enlace del álbum",
                Tipo::Artista => "Copiar el enlace del artista",
                _ => "Copiar el enlace de la lista",
            };
            l.push(op(t, ic(|i| i.get_enlace()), move || app().copiar(&uri)));
        }
        self.menu(x, y, l);
    }

    // ── Buscar ──────────────────────────────────────────────────────────────

    fn buscar_luego(&self, t: String) {
        self.buscar_reloj.start(slint::TimerMode::SingleShot, Duration::from_millis(320), move || app().buscar(&t));
    }

    pub fn buscar(&self, t: &str) {
        self.buscar_reloj.stop();
        let t = t.trim();
        if t.is_empty() {
            return self.ir(Ruta::Explorar);
        }
        // Un enlace de Spotify pegado lleva directamente a lo que enlaza
        let enlace = regex_lite::Regex::new(r"(?:open\.spotify\.com/(?:intl-[a-z]+/)?|spotify:)(track|album|playlist|artist)[/:]([A-Za-z0-9]{22})").unwrap();
        if let Some(m) = enlace.captures(t) {
            let id = m[2].to_string();
            let r = match &m[1] {
                "album" => Some(Ruta::Album(id.clone())),
                "playlist" => Some(Ruta::Lista(id.clone())),
                "artist" => Some(Ruta::Artista(id.clone())),
                _ => None,
            };
            match r {
                Some(r) => self.ir(r),
                None => {
                    red::lanzar(move || s::cancion(&id), |r| match r {
                        Ok(Some(p)) if !p.album.id.is_empty() => app().ir(Ruta::Album(p.album.id.clone())),
                        _ => app().aviso("No encuentro esa canción"),
                    });
                }
            }
            return;
        }
        let que = if let Ruta::Buscar { que, .. } = self.ruta() { que } else { 0 };
        self.ir(Ruta::Buscar { texto: t.into(), que });
    }

    /// Elegir un resultado es lo que hace que merezca la pena recordar la búsqueda.
    fn recordar_busqueda(&self) {
        let Ruta::Buscar { texto, .. } = self.ruta() else { return };
        if texto.chars().count() < 2 {
            return;
        }
        let mut l: Vec<String> = ajustes::valor("recientes").as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        l.retain(|x| x.to_lowercase() != texto.to_lowercase());
        l.insert(0, texto);
        l.truncate(10);
        ajustes::poner("recientes", l);
        ajustes::guardar();
    }

    // ── Los botones ─────────────────────────────────────────────────────────

    fn enlazar(&self, v: &Ventana) {
        let a = A::get(v);
        a.on_inicio(|| app().ir(Ruta::Inicio));
        a.on_explorar(|| app().ir(Ruta::Explorar));
        a.on_atras(|| app().atras());
        a.on_adelante(|| app().adelante());
        a.on_buscar(|t| app().buscar_luego(t.into()));
        a.on_buscar_ya(|t| app().buscar(&t));
        a.on_filtro(|i| {
            let a = app();
            if let Ruta::Buscar { texto, .. } = a.ruta() {
                a.ir(Ruta::Buscar { texto, que: i as u8 });
            }
        });
        a.on_reciente(|i| {
            let a = app();
            let t = ajustes::valor("recientes")[i as usize].as_str().unwrap_or("").to_string();
            a.e(|e| e.set_busqueda(t.as_str().into()));
            a.buscar(&t);
        });
        a.on_borrar_recientes(|| {
            ajustes::poner("recientes", Vec::<String>::new());
            ajustes::guardar();
            app().e(|e| e.set_recientes(modelo(vec![])));
        });
        a.on_entrar(|| app().entrar());
        a.on_ver_ajustes(|| app().ir(Ruta::Ajustes));
        a.on_reintentar(|| {
            let a = app();
            if a.e(|e| e.get_fallo_boton()) == "Entrar" {
                a.entrar();
            } else {
                a.mostrar();
                a.cargar_biblioteca();
            }
        });
        a.on_menu_cuenta(|x, y| {
            let a = app();
            a.menu(x - 200.0, y, vec![
                op("Ajustes", Some(a.i(|i| i.get_ajustes())), || app().ir(Ruta::Ajustes)),
                raya(),
                op("Salir de la cuenta", Some(a.i(|i| i.get_salir())), || app().salir_cuenta()),
            ]);
        });

        a.on_bib_mover(|y, h| app().bib_mover(y, h));
        a.on_bib_abrir(|i| {
            let a = app();
            if let Some(r) = a.de_bib(i).and_then(|x| Ruta::de_cosa(&x)) {
                a.ir(r);
            }
        });
        a.on_bib_tocar(|i| {
            let a = app();
            if let Some(x) = a.de_bib(i) {
                a.tocar_cosa(&x);
            }
        });
        a.on_bib_menu(|i, x, y| {
            let a = app();
            if let Some(co) = a.de_bib(i) {
                a.menu_cosa(x, y, co);
            }
        });
        a.on_bib_chip(|i| {
            let a = app();
            let n = i as u8 + 1;
            a.bib_filtro.set(if a.bib_filtro.get() == n { 0 } else { n });
            let f = a.bib_filtro.get();
            a.e(|e| e.set_bib_chips(chips(&["Listas", "Artistas", "Álbumes"], if f > 0 { Some(f as usize - 1) } else { None })));
            a.filtrar_bib();
        });
        a.on_bib_buscar(|t| {
            let a = app();
            *a.bib_busca.borrow_mut() = t.into();
            a.filtrar_bib();
        });
        a.on_bib_ordenar(|x, y| {
            let ahora = ajustes::texto("orden");
            app().menu(x - 120.0, y, BIB_ORDENES.iter().map(|(k, t)| {
                marcada(*t, *k == ahora, move || {
                    ajustes::poner("orden", *k);
                    ajustes::guardar();
                    let a = app();
                    a.e(|e| e.set_bib_orden((*t).into()));
                    a.filtrar_bib();
                })
            }).collect());
        });
        a.on_bib_plegar(|| {
            let a = app();
            let si = !a.e(|e| e.get_bib_cerrada());
            a.e(|e| e.set_bib_cerrada(si));
            ajustes::poner("bib_cerrada", si);
            ajustes::guardar();
        });
        a.on_bib_ancho(|w| {
            app().e(|e| e.set_bib_ancho(w));
            ajustes::poner("bib_ancho", w as f64);
        });
        a.on_crear_lista(|| app().nueva_lista("", vec![]));

        a.on_abrir(|id| {
            let a = app();
            a.recordar_busqueda();
            let r = a.cosas.borrow().get(id as usize).and_then(Ruta::de_cosa);
            if let Some(r) = r {
                a.ir(r);
            }
        });
        a.on_tocar(|id| {
            let a = app();
            a.recordar_busqueda();
            let x = a.cosas.borrow().get(id as usize).cloned();
            if let Some(x) = x {
                a.tocar_cosa(&x);
            }
        });
        a.on_menu_cosa(|id, x, y| {
            let a = app();
            let co = a.cosas.borrow().get(id as usize).cloned();
            if let Some(co) = co {
                a.menu_cosa(x, y, co);
            }
        });
        a.on_senalar(|id| {
            let a = app();
            let co = a.cosas.borrow().get(id as usize).cloned();
            if let Some(co) = co {
                a.tenir(&co);
            }
        });
        a.on_ver_todo(|n| {
            let a = app();
            let r = a.estantes.borrow().get(n as usize).and_then(|x| x.todo.clone());
            if let Some(r) = r {
                a.ir(r);
            }
        });
        a.on_ver_estante(|n, d, h, px| {
            let a = app();
            a.son.px_tarjeta.set(px.max(1) as u16);
            a.ver_estante(n, d.max(0) as usize, h.max(0) as usize, px.clamp(1, 640) as u16)
        });
        a.on_cuadro(|i| {
            let a = app();
            let x = a.cuadros.borrow().get(i as usize).cloned();
            if let Some(x) = x {
                a.ir(Ruta::Categoria { uri: x.uri, titulo: x.titulo, color: x.color });
            }
        });
        a.on_centro_mover(|y, h| app().centro_mover(y, h));

        a.on_ver_cabecera(|px, w, h| {
            let a = app();
            let n = (px.clamp(1, 1200) as u16, w.clamp(1, 4000) as u16, h.clamp(1, 1600) as u16);
            if a.cab_px.replace(n) != n {
                a.ver_cabecera();
            }
        });
        a.on_cab_tocar(|| {
            let a = app();
            let suena = { let p = a.pagina.borrow(); a.suena_uri(&a.uri_pagina(&p)) };
            if suena {
                a.alternar();
            } else {
                a.tocar_pagina(None);
            }
        });
        a.on_cab_guardar(|| {
            let a = app();
            let u = a.pagina.borrow().cosa.uri();
            a.guardar(u, false);
        });
        a.on_cab_menu(|x, y| {
            let a = app();
            let co = a.pagina.borrow().cosa.clone();
            a.menu_cosa(x, y, co);
        });
        a.on_cab_dueno(|| {
            let a = app();
            let id = a.pagina.borrow().cosa.artistas.first().map(|x| x.id.clone());
            if let Some(id) = id.filter(|i| !i.is_empty()) {
                a.ir(Ruta::Artista(id));
            }
        });
        a.on_cab_ordenar(|x, y| {
            let a = app();
            let (ahora, fechas) = { let p = a.pagina.borrow(); (p.orden, !p.de_album) };
            a.menu(x - 120.0, y, ORDENES.iter().enumerate().filter(|(i, _)| *i != 4 || fechas).map(|(i, t)| {
                marcada(*t, ahora as usize == i, move || {
                    let a = app();
                    a.pagina.borrow_mut().orden = i as u8;
                    a.e(|e| e.set_cab_orden((*t).into()));
                    a.ordenar_filas();
                    a.mas_filas();
                })
            }).collect());
        });
        a.on_cab_buscar(|t| {
            let a = app();
            a.pagina.borrow_mut().busca = t.into();
            a.ordenar_filas();
            a.mas_filas();
        });
        a.on_fila_tocar(|i| {
            let a = app();
            a.recordar_busqueda();
            a.fila_tocar(i as usize)
        });
        a.on_soltar(|| app().ventana().invoke_enfocar());
        a.on_fila_elegir(|i| {
            let a = app();
            a.ventana().invoke_enfocar();
            let antes = a.pagina.borrow_mut().elegida.replace(i as usize);
            if let Some(x) = antes {
                a.con_fila(x, |f| f.elegida = false);
            }
            a.con_fila(i as usize, |f| f.elegida = true);
        });
        a.on_fila_menu(|i, x, y| {
            let a = app();
            A::get(&a.ventana()).invoke_fila_elegir(i);
            if let Some(p) = a.pista_de(i) {
                let de = { let g = a.pagina.borrow(); (g.mia && g.cosa.tipo == Tipo::Lista).then(|| (g.cosa.id.clone(), g.cosa.nombre.clone())) };
                a.menu_pista(x, y, p, de);
            }
        });
        a.on_fila_guardar(|i| {
            let a = app();
            if let Some(p) = a.pista_de(i) {
                a.guardar(p.uri(), true);
            }
        });
        a.on_fila_artista(|i| {
            let a = app();
            if let Some(id) = a.pista_de(i).and_then(|p| p.artistas.first().map(|x| x.id.clone())) {
                a.ir(Ruta::Artista(id));
            }
        });
        a.on_fila_album(|i| {
            let a = app();
            if let Some(id) = a.pista_de(i).map(|p| p.album.id.clone()).filter(|x| !x.is_empty()) {
                a.ir(Ruta::Album(id));
            }
        });
        a.on_filas_mas(|| {
            let a = app();
            let cortas = {
                let mut p = a.pagina.borrow_mut();
                p.cortas = !p.cortas;
                p.vistas = if p.cortas { p.pistas.iter().take(5).cloned().collect() } else { p.pistas.clone() };
                p.cortas
            };
            a.e(|e| e.set_filas_mas(if cortas { "Ver más" } else { "Ver menos" }.into()));
            a.rehacer_filas();
        });
        a.on_disco_chip(|i| {
            let a = app();
            a.pagina.borrow_mut().grupo = i as usize;
            a.pintar_disco(None);
        });

        a.on_opcion(|i| app().elegir_opcion(i as usize));
        a.on_menu_buscar(|t| app().pintar_menu(&t));
        a.on_cerrar_menu(|| app().cerrar_menu());
        a.on_aviso_boton(|| {
            let a = app();
            a.e(|e| e.set_aviso("".into()));
            let f = a.aviso_hacer.borrow_mut().take();
            if let Some(f) = f {
                f();
            }
        });
        a.on_dialogo(|si, t| {
            let a = app();
            a.e(|e| e.set_dialogo(false));
            let f = a.dialogo_hacer.borrow_mut().take();
            if let Some(f) = f {
                f(si.then(|| t.to_string()));
            }
            a.ventana().invoke_enfocar();
        });

        a.on_ajuste_si(|k, v| {
            ajustes::poner(&k, v);
            app().cambia_ajuste(&k);
        });
        a.on_ajuste_valor(|k, v| {
            if k == "fundido" {
                ajustes::poner("fundido", (v as f64 * 12.0).round());
            }
            app().cambia_ajuste(&k);
        });
        a.on_ajuste_cual(|k, i| {
            let id = if k == "acento" { ACENTOS.get(i as usize).map(|x| x.0) } else { FONDOS.get(i as usize).map(|x| x.0) };
            if let Some(id) = id {
                ajustes::poner(&k, id);
            }
            app().cambia_ajuste(&k);
        });
        a.on_ajuste_elegir(|k, x, y| {
            let ahora = ajustes::texto(&k);
            app().menu(x, y, [("alta", "Alta"), ("baja", "Baja")].into_iter().map(|(id, t)| {
                let k = k.to_string();
                marcada(t, id == ahora || (id == "alta" && ahora.is_empty()), move || {
                    ajustes::poner(&k, id);
                    app().cambia_ajuste(&k);
                })
            }).collect());
        });
        a.on_ajuste_boton(|k| if k == "entrar" { app().entrar() } else { app().salir_cuenta() });
    }
}

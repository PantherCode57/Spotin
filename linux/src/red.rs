//! Peticiones a internet y el trabajo que no se hace en el hilo de la interfaz.
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

pub const NAVEGADOR: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/144.0.0.0 Safari/537.36";

pub fn agente() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(40)))
            .max_idle_connections(6)
            .max_idle_connections_per_host(3)
            .http_status_as_error(false)
            .build()
            .into()
    })
}

pub struct Respuesta {
    pub estado: u16,
    pub cuerpo: Vec<u8>,
    pub esperar: Option<u64>,
}

impl Respuesta {
    pub fn texto(&self) -> String {
        String::from_utf8_lossy(&self.cuerpo).into_owned()
    }
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.cuerpo).unwrap_or(serde_json::Value::Null)
    }
}

fn explicar(e: ureq::Error) -> String {
    match e {
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => "No hay conexión a internet".into(),
        ureq::Error::Timeout(_) => "Tarda demasiado en contestar".into(),
        ureq::Error::Io(_) => "Se ha cortado la conexión".into(),
        otro => otro.to_string(),
    }
}

const TOPE: u64 = 40 * 1024 * 1024;

fn leer(mut r: ureq::http::Response<ureq::Body>) -> Result<Respuesta, String> {
    let estado = r.status().as_u16();
    let esperar = r.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
    let cuerpo = r.body_mut().with_config().limit(TOPE).read_to_vec().map_err(explicar)?;
    Ok(Respuesta { estado, cuerpo, esperar })
}

pub fn traer(url: &str, cabeceras: &[(&str, &str)]) -> Result<Respuesta, String> {
    let mut p = agente().get(url);
    for (k, v) in cabeceras {
        p = p.header(*k, *v);
    }
    leer(p.call().map_err(explicar)?)
}

pub fn enviar(url: &str, cabeceras: &[(&str, &str)], cuerpo: &str) -> Result<Respuesta, String> {
    let mut p = agente().post(url);
    for (k, v) in cabeceras {
        p = p.header(*k, *v);
    }
    leer(p.send(cuerpo).map_err(explicar)?)
}

pub fn escapar(t: &str) -> String {
    let mut s = String::with_capacity(t.len() * 3);
    for b in t.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

// ── Trabajo en otros hilos ──────────────────────────────────────────────────

type Tarea = Box<dyn FnOnce() + Send>;

struct Cola {
    tareas: Mutex<VecDeque<Tarea>>,
    hay: Condvar,
}

fn cola(hilos: usize, celda: &'static OnceLock<Arc<Cola>>) -> &'static Arc<Cola> {
    celda.get_or_init(|| {
        let c = Arc::new(Cola { tareas: Mutex::new(VecDeque::new()), hay: Condvar::new() });
        for n in 0..hilos {
            let c = c.clone();
            std::thread::Builder::new()
                .name(format!("tarea{n}"))
                // Pila corta: leer JSON y fotos no pide más, y es memoria por cada hilo
                .stack_size(1024 * 1024)
                .spawn(move || loop {
                    let t = {
                        let mut q = c.tareas.lock().unwrap();
                        loop {
                            if let Some(t) = q.pop_front() {
                                break t;
                            }
                            q = c.hay.wait(q).unwrap();
                        }
                    };
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(t));
                })
                .expect("sin hilos");
        }
        c
    })
}

static DATOS: OnceLock<Arc<Cola>> = OnceLock::new();
static FOTOS: OnceLock<Arc<Cola>> = OnceLock::new();

type Caja = Box<dyn Any + Send>;
thread_local! {
    static ESPERAN: RefCell<HashMap<u64, Box<dyn FnOnce(Caja)>>> = RefCell::new(HashMap::new());
    static NUMERO: Cell<u64> = const { Cell::new(0) };
}

fn lanzar_en<T: Send + 'static>(c: &'static Arc<Cola>, hacer: impl FnOnce() -> T + Send + 'static, luego: impl FnOnce(T) + 'static) -> u64 {
    let id = NUMERO.with(|n| {
        n.set(n.get() + 1);
        n.get()
    });
    ESPERAN.with(|e| {
        e.borrow_mut().insert(id, Box::new(move |c: Caja| {
            if let Ok(v) = c.downcast::<T>() {
                luego(*v)
            }
        }))
    });
    let t: Tarea = Box::new(move || {
        let r: Caja = Box::new(hacer());
        let _ = slint::invoke_from_event_loop(move || {
            let f = ESPERAN.with(|e| e.borrow_mut().remove(&id));
            if let Some(f) = f {
                f(r)
            }
        });
    });
    c.tareas.lock().unwrap().push_back(t);
    c.hay.notify_one();
    id
}

/// Hace algo fuera del hilo de la interfaz y vuelve a él con el resultado.
pub fn lanzar<T: Send + 'static>(hacer: impl FnOnce() -> T + Send + 'static, luego: impl FnOnce(T) + 'static) -> u64 {
    lanzar_en(cola(4, &DATOS), hacer, luego)
}

/// Lo mismo para las fotos, en sus propios hilos: así no hacen esperar a lo demás.
pub fn lanzar_foto<T: Send + 'static>(hacer: impl FnOnce() -> T + Send + 'static, luego: impl FnOnce(T) + 'static) -> u64 {
    lanzar_en(cola(3, &FOTOS), hacer, luego)
}

/// Devuelve al sistema la memoria que ya no se usa.
pub fn soltar_memoria() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Que cada hilo no se guarde su propio montón de memoria.
pub fn ahorrar_memoria() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 2);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 256 * 1024);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 128 * 1024);
    }
}

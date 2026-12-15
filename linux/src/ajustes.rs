//! Lo que Spotin recuerda, y en qué carpetas.
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

fn carpeta(variable: &str, por_defecto: &str) -> PathBuf {
    if let Some(d) = std::env::var_os("SPOTIN_DATOS") {
        return PathBuf::from(d);
    }
    let base = std::env::var_os(variable).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| {
        let casa = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
        casa.join(por_defecto)
    });
    base.join("Spotin")
}

pub fn datos() -> PathBuf {
    carpeta("XDG_CONFIG_HOME", ".config")
}
pub fn cache() -> PathBuf {
    let mut c = carpeta("XDG_CACHE_HOME", ".cache");
    if std::env::var_os("SPOTIN_DATOS").is_some() {
        c = c.join("cache");
    }
    c
}

/// Guarda sin dejar el archivo a medias, y solo para el propio usuario.
pub fn escribir(ruta: &PathBuf, contenido: &[u8]) -> std::io::Result<()> {
    if let Some(p) = ruta.parent() {
        std::fs::create_dir_all(p)?;
    }
    let nuevo = ruta.with_extension("nuevo");
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&nuevo)?;
        f.write_all(contenido)?;
    }
    #[cfg(not(unix))]
    std::fs::write(&nuevo, contenido)?;
    std::fs::rename(&nuevo, ruta)
}

fn defecto(clave: &str) -> Value {
    match clave {
        "volumen" => json!(0.8),
        "repetir" => json!("no"),
        "seguir" | "normalizar" | "intro" | "panel" => json!(true),
        "acento" | "fondo" => json!("original"),
        "escala" => json!(1.0),
        "bib_ancho" | "panel_ancho" => json!(320),
        "orden" => json!("recientes"),
        "ancho" => json!(1280),
        "alto" => json!(820),
        "recientes" => json!([]),
        _ => Value::Null,
    }
}

fn mapa() -> &'static Mutex<Map<String, Value>> {
    static M: OnceLock<Mutex<Map<String, Value>>> = OnceLock::new();
    M.get_or_init(|| {
        let m = std::fs::read(datos().join("ajustes.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        Mutex::new(m.and_then(|v| v.as_object().cloned()).unwrap_or_default())
    })
}

pub fn valor(clave: &str) -> Value {
    mapa().lock().unwrap().get(clave).cloned().unwrap_or_else(|| defecto(clave))
}
pub fn texto(clave: &str) -> String {
    valor(clave).as_str().unwrap_or_default().to_string()
}
pub fn numero(clave: &str) -> f64 {
    valor(clave).as_f64().unwrap_or_default()
}
pub fn si(clave: &str) -> bool {
    valor(clave).as_bool().unwrap_or_default()
}
pub fn poner(clave: &str, v: impl Into<Value>) {
    mapa().lock().unwrap().insert(clave.into(), v.into());
}
pub fn guardar() {
    let t = serde_json::to_vec(&*mapa().lock().unwrap()).unwrap_or_default();
    let _ = escribir(&datos().join("ajustes.json"), &t);
}

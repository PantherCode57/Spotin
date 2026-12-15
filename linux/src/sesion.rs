//! La sesión de Spotify. Se entra en la página de Spotify de verdad, que abre «spotin-cuenta»: un
//! programa aparte que dura unos segundos. Spotin nunca ve la contraseña.
use crate::ajustes;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct Llaves {
    pub autorizacion: String,
    pub cliente: String,
    pub version: String,
    /// Si son de una cuenta o de alguien que no ha entrado.
    pub con_cuenta: bool,
    /// El archivo principal de la web de Spotify, de donde salen los identificadores de las consultas.
    pub web: String,
    pub desde: u64,
}

const DURAN: u64 = 50 * 60;
static LLAVES: Mutex<Option<Llaves>> = Mutex::new(None);
static PIDIENDO: Mutex<()> = Mutex::new(());

pub fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn archivo() -> PathBuf {
    ajustes::cache().join("llaves.json")
}

fn leer(v: &Value) -> Option<Llaves> {
    let t = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let l = Llaves {
        autorizacion: t("autorizacion"),
        cliente: t("cliente"),
        version: t("version"),
        web: t("web"),
        con_cuenta: v["cuenta"].as_bool().unwrap_or(false),
        desde: v["desde"].as_u64().unwrap_or_else(ahora),
    };
    (!l.autorizacion.is_empty() && !l.cliente.is_empty()).then_some(l)
}

fn programa() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("SPOTIN_CUENTA") {
        return Some(PathBuf::from(p));
    }
    let junto = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).and_then(|p| p.parent().map(|d| d.join("spotin-cuenta")));
    [junto, Some(PathBuf::from("/usr/lib/spotin/spotin-cuenta")), Some(PathBuf::from("/opt/spotin/spotin-cuenta"))]
        .into_iter()
        .flatten()
        .find(|p| p.exists())
}

fn correr(que: &str) -> Result<Value, String> {
    let p = programa().ok_or("Falta spotin-cuenta, que es quien abre la página de Spotify")?;
    let r = Command::new(p)
        .arg(que)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("No se ha podido abrir la página de Spotify ({e})"))?;
    let texto = String::from_utf8_lossy(&r.stdout);
    let v: Value = texto.lines().rev().find_map(|l| serde_json::from_str(l).ok()).unwrap_or(Value::Null);
    match v["error"].as_str() {
        Some(e) => Err(e.to_string()),
        None if v.is_null() => Err("Faltan piezas de WebKit para abrir la página de Spotify".into()),
        None => Ok(v),
    }
}

/// Las llaves para pedir cosas a Spotify; se renuevan solas antes de caducar. Puede tardar.
pub fn llaves(forzar: bool) -> Result<Llaves, String> {
    let vale = |l: &Llaves| ahora().saturating_sub(l.desde) < DURAN;
    if !forzar {
        if let Some(l) = LLAVES.lock().unwrap().as_ref().filter(|l| vale(l)) {
            return Ok(l.clone());
        }
    }
    let antes = LLAVES.lock().unwrap().as_ref().map(|l| l.desde);
    let _uno = PIDIENDO.lock().unwrap();
    // Otro hilo las ha podido pedir mientras se esperaba
    if let Some(l) = LLAVES.lock().unwrap().as_ref().filter(|l| vale(l) && (!forzar || Some(l.desde) != antes)) {
        return Ok(l.clone());
    }
    if !forzar {
        if let Some(l) = std::fs::read(archivo()).ok().and_then(|b| serde_json::from_slice(&b).ok()).and_then(|v| leer(&v)).filter(vale) {
            *LLAVES.lock().unwrap() = Some(l.clone());
            return Ok(l);
        }
    }
    let l = leer(&correr("llaves")?).ok_or("Spotify no ha contestado")?;
    let v = json!({ "autorizacion": l.autorizacion, "cliente": l.cliente, "version": l.version, "web": l.web, "cuenta": l.con_cuenta, "desde": l.desde });
    let _ = ajustes::escribir(&archivo(), v.to_string().as_bytes());
    *LLAVES.lock().unwrap() = Some(l.clone());
    Ok(l)
}

pub fn con_cuenta() -> bool {
    LLAVES.lock().unwrap().as_ref().is_some_and(|l| l.con_cuenta)
}

fn olvidar() {
    *LLAVES.lock().unwrap() = None;
    let _ = std::fs::remove_file(archivo());
}

/// Abre la página de Spotify para entrar. Espera a que se cierre.
pub fn entrar() -> Result<bool, String> {
    let v = correr("entrar")?;
    olvidar();
    Ok(v["cuenta"].as_bool().unwrap_or(false))
}

pub fn salir() -> Result<(), String> {
    correr("salir")?;
    olvidar();
    Ok(())
}

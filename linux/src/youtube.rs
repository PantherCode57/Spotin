//! De dónde sale el sonido: se busca la canción en YouTube Music y YouTube da la dirección del audio.
use crate::parecido::{elegir, Candidato};
use crate::red;
use crate::spotify::Pista;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const BUSCAR: &str = "https://music.youtube.com/youtubei/v1/search?prettyPrint=false";
const REPRODUCTOR: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const CANCIONES: &str = "EgWKAQIIAWoKEAkQBRAKEAMQBA==";
const VIDEOS: &str = "EgWKAQIQAWoKEAkQBRAKEAMQBA==";
// El mismo cliente que usa yt-dlp sin motor de JavaScript
const CLIENTE: &str = "VISIONOS";
const VERSION: &str = "0.1";
const SAFARI: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

#[derive(Clone, Debug)]
pub struct Audio {
    pub video: String,
    pub url: String,
    pub bytes: u64,
    pub kbps: u32,
    /// Cuánto más alto que lo normal suena, en decibelios.
    pub alto: f32,
}

fn es_video(v: &str) -> bool {
    v.len() == 11 && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

// ── Buscar ──────────────────────────────────────────────────────────────────

fn encontradas() -> &'static Mutex<HashMap<String, String>> {
    static M: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    M.get_or_init(|| {
        let v: Value = std::fs::read(crate::ajustes::cache().join("youtube.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let mut m: HashMap<String, String> = v.as_object().map(|o| o.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()).unwrap_or_default();
        if m.len() > 4000 {
            m.clear();
        }
        Mutex::new(m)
    })
}

fn apuntar(pista: &str, video: Option<&str>) {
    let mut m = encontradas().lock().unwrap();
    match video {
        Some(v) => m.insert(pista.into(), v.into()),
        None => m.remove(pista),
    };
    let t = json!(*m).to_string();
    drop(m);
    let _ = crate::ajustes::escribir(&crate::ajustes::cache().join("youtube.json"), t.as_bytes());
}

fn filas<'a>(v: &'a Value, salen: &mut Vec<&'a Value>) {
    match v {
        Value::Object(o) => match o.get("musicResponsiveListItemRenderer") {
            Some(f) => salen.push(f),
            None => o.values().for_each(|x| filas(x, salen)),
        },
        Value::Array(a) => a.iter().for_each(|x| filas(x, salen)),
        _ => {}
    }
}

fn trozos(f: &Value, columna: usize) -> Vec<&str> {
    f.pointer(&format!("/flexColumns/{columna}/musicResponsiveListItemFlexColumnRenderer/text/runs"))
        .and_then(|r| r.as_array())
        .map(|a| a.iter().filter_map(|x| x["text"].as_str()).collect())
        .unwrap_or_default()
}

fn leer_fila(f: &Value) -> Option<Candidato> {
    let video = f["playlistItemData"]["videoId"]
        .as_str()
        .or_else(|| f.pointer("/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/watchEndpoint/videoId").and_then(|v| v.as_str()))?;
    if !es_video(video) {
        return None;
    }
    // «Artista, Artista • Álbum • 3:21»
    let mut partes = vec![String::new()];
    for t in trozos(f, 1) {
        if t.trim() == "•" {
            partes.push(String::new());
        } else {
            partes.last_mut().unwrap().push_str(t);
        }
    }
    let es_tiempo = |t: &str| t.contains(':') && t.trim().chars().all(|c| c.is_ascii_digit() || c == ':');
    let segundos = partes.iter().find(|t| es_tiempo(t)).map(|t| t.trim().split(':').fold(0, |a, n| a * 60 + n.parse::<u32>().unwrap_or(0))).unwrap_or(0);
    Some(Candidato { video: video.into(), titulo: trozos(f, 0).concat(), artista: partes.iter().find(|t| !es_tiempo(t)).cloned().unwrap_or_default(), segundos })
}

fn candidatos(texto: &str, filtro: &str) -> Result<Vec<Candidato>, String> {
    let cuerpo = json!({ "context": { "client": { "clientName": "WEB_REMIX", "clientVersion": "1.20260213.01.00", "hl": "es", "gl": "ES" } }, "query": texto, "params": filtro });
    let r = red::enviar(BUSCAR, &[("content-type", "application/json"), ("origin", "https://music.youtube.com"), ("user-agent", red::NAVEGADOR)], &cuerpo.to_string())?;
    if r.estado != 200 {
        return Err(format!("YouTube Music ha contestado {}", r.estado));
    }
    let v = r.json();
    let mut f = Vec::new();
    filas(&v, &mut f);
    Ok(f.into_iter().filter_map(leer_fila).collect())
}

fn buscar(p: &Pista) -> Result<String, String> {
    if let Some(v) = encontradas().lock().unwrap().get(&p.id).filter(|v| es_video(v)) {
        return Ok(v.clone());
    }
    let texto = match p.artistas.first() {
        Some(a) => format!("{} {}", a.nombre, p.nombre),
        None => p.nombre.clone(),
    };
    let mut mejor = elegir(p, candidatos(&texto, CANCIONES)?);
    if mejor.as_ref().is_none_or(|m| m.0 < 0.72) {
        if let Some(v) = candidatos(&texto, VIDEOS).ok().and_then(|l| elegir(p, l)) {
            if mejor.as_ref().is_none_or(|m| v.0 > m.0 + 0.05) {
                mejor = Some(v);
            }
        }
    }
    match mejor {
        Some((n, c)) if n >= 0.45 => {
            apuntar(&p.id, Some(&c.video));
            Ok(c.video)
        }
        _ => Err("No he encontrado esta canción en YouTube Music".into()),
    }
}

// ── El audio ────────────────────────────────────────────────────────────────

static VISITANTE: Mutex<String> = Mutex::new(String::new());

/// Quién es esta visita para YouTube, como le pasa a cualquier navegador sin cuenta.
fn visitante() -> Result<String, String> {
    {
        let v = VISITANTE.lock().unwrap();
        if !v.is_empty() {
            return Ok(v.clone());
        }
    }
    let t = red::traer("https://www.youtube.com/sw.js_data", &[("user-agent", red::NAVEGADOR)])?.texto();
    let v = regex_lite::Regex::new(r#""(Cg[A-Za-z0-9%_\-]{20,})""#).unwrap().captures(&t).map(|c| c[1].replace("%3D", "=").replace("%253D", "=")).unwrap_or_default();
    *VISITANTE.lock().unwrap() = v.clone();
    Ok(v)
}

fn explicar(estado: &str, razon: &str) -> String {
    let r = razon.to_lowercase();
    if r.contains("bot") || r.contains("robot") {
        "YouTube pide demostrar que no eres un robot. Prueba otra vez en un rato.".into()
    } else if estado == "AGE_CHECK_REQUIRED" || r.contains("edad") || r.contains("age") {
        "YouTube pide iniciar sesión para esta canción, por la edad".into()
    } else if estado == "UNPLAYABLE" || estado == "ERROR" {
        "Esta canción no está disponible en YouTube".into()
    } else if razon.is_empty() {
        "YouTube no ha dado el audio".into()
    } else {
        razon.chars().take(140).collect()
    }
}

fn pedir(video: &str, calidad: &str) -> Result<Audio, String> {
    let visita = visitante()?;
    let mut cliente = json!({ "clientName": CLIENTE, "clientVersion": VERSION, "deviceMake": "Apple", "deviceModel": "RealityDevice14,1", "osName": "visionOS", "osVersion": "1.3.21O771", "hl": "es", "gl": "ES" });
    if !visita.is_empty() {
        cliente["visitorData"] = json!(visita);
    }
    let cuerpo = json!({ "context": { "client": cliente }, "videoId": video, "contentCheckOk": true, "racyCheckOk": true });
    let r = red::enviar(
        REPRODUCTOR,
        &[("content-type", "application/json"), ("x-youtube-client-name", "101"), ("x-youtube-client-version", VERSION), ("origin", "https://www.youtube.com"), ("user-agent", SAFARI), ("x-goog-visitor-id", &visita)],
        &cuerpo.to_string(),
    )?;
    if r.estado != 200 {
        return Err(format!("YouTube ha contestado {}", r.estado));
    }
    let v = r.json();
    let estado = v["playabilityStatus"]["status"].as_str().unwrap_or("");
    if estado != "OK" {
        return Err(explicar(estado, v["playabilityStatus"]["reason"].as_str().unwrap_or("")));
    }
    if v["videoDetails"]["videoId"].as_str().is_some_and(|x| x != video) {
        return Err("YouTube ha dado otro vídeo".into());
    }
    // Solo AAC, que es lo que se descodifica aquí: 139 es el pequeño y 140 el bueno
    let mut l: Vec<(u64, Audio)> = v
        .pointer("/streamingData/adaptiveFormats")
        .and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter(|f| f["mimeType"].as_str().is_some_and(|m| m.starts_with("audio/mp4") && m.contains("mp4a.40")))
                .filter_map(|f| {
                    let bytes = f["contentLength"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0);
                    let tasa = f["averageBitrate"].as_u64().or(f["bitrate"].as_u64()).unwrap_or(0);
                    Some((tasa, Audio { video: video.into(), url: f["url"].as_str()?.into(), bytes, kbps: (tasa / 1000) as u32, alto: f["loudnessDb"].as_f64().unwrap_or(0.0) as f32 }))
                })
                .filter(|(_, a)| a.bytes > 0 && a.url.starts_with("https://"))
                .collect()
        })
        .unwrap_or_default();
    l.sort_by_key(|x| x.0);
    let cual = if calidad == "baja" { l.into_iter().next() } else { l.into_iter().next_back() };
    cual.map(|x| x.1).ok_or_else(|| "YouTube no ha dado el audio".into())
}

/// El audio de una canción, listo para descargar.
pub fn audio(p: &Pista, calidad: &str) -> Result<Audio, String> {
    let video = buscar(p)?;
    match pedir(&video, calidad) {
        Ok(a) => Ok(a),
        // El vídeo apuntado puede haber desaparecido: se busca otro una vez
        Err(e) if e.contains("no está disponible") => {
            apuntar(&p.id, None);
            let otro = buscar(p)?;
            if otro == video {
                return Err(e);
            }
            pedir(&otro, calidad)
        }
        Err(e) => {
            // Con otra visita puede ir
            VISITANTE.lock().unwrap().clear();
            Err(e)
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_una_fila_de_resultados() {
        let f = json!({ "playlistItemData": { "videoId": "mw2XM-PSqXY" }, "flexColumns": [
            { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "MALAMENTE" }] } } },
            { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "ROSALÍA" }, { "text": " • " }, { "text": "El Mal Querer" }, { "text": " • " }, { "text": "2:31" }] } } }] });
        let c = leer_fila(&f).unwrap();
        assert_eq!((c.titulo.as_str(), c.artista.as_str(), c.segundos), ("MALAMENTE", "ROSALÍA", 151));
        assert!(leer_fila(&json!({ "playlistItemData": { "videoId": "../../malo" } })).is_none());
    }
}

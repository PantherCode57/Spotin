//! La letra: la de Spotify y, si no la tiene, la de LRCLIB.
use crate::red;
use crate::spotify::{self, Letra, Pista};
use serde_json::Value;

const LRCLIB: &str = "https://lrclib.net/api/";

fn titulo(t: &str) -> String {
    let t = t.split(" - ").next().unwrap_or(t);
    let sobran = ["feat", "ft.", "with ", "remaster", "live", "version", "versión", "edit", "mono", "stereo", "deluxe", "bonus"];
    match t.find([' ']).and(t.find(['(', '['])) {
        Some(i) if i > 0 && sobran.iter().any(|s| t[i..].to_lowercase().contains(s)) => t[..i].trim().to_string(),
        _ => t.trim().to_string(),
    }
}

pub fn leer_lrc(texto: &str) -> Vec<(u32, String)> {
    let mut l = Vec::new();
    for linea in texto.lines() {
        let mut resto = linea.trim();
        let mut marcas = Vec::new();
        while let Some(f) = resto.strip_prefix('[').and_then(|_| resto.find(']')) {
            let m = &resto[1..f];
            if let Some((min, s)) = m.split_once(':') {
                if let (Ok(a), Ok(b)) = (min.parse::<u32>(), s.parse::<f64>()) {
                    marcas.push(((a as f64 * 60.0 + b) * 1000.0).round() as u32);
                }
            }
            resto = resto[f + 1..].trim_start();
        }
        l.extend(marcas.into_iter().map(|m| (m, resto.to_string())));
    }
    l.sort_by_key(|x| x.0);
    l
}

fn convertir(v: &Value) -> Option<Letra> {
    if let Some(t) = v["syncedLyrics"].as_str().filter(|t| !t.is_empty()) {
        return Some(Letra { al_ritmo: true, lineas: leer_lrc(t), fuente: "LRCLIB".into() });
    }
    v["plainLyrics"].as_str().filter(|t| !t.is_empty()).map(|t| Letra { al_ritmo: false, lineas: t.lines().map(|l| (0, l.trim().to_string())).collect(), fuente: "LRCLIB".into() })
}

fn traer(ruta: &str, datos: &[(&str, String)]) -> Option<Value> {
    let q: Vec<String> = datos.iter().filter(|d| !d.1.is_empty()).map(|(k, v)| format!("{k}={}", red::escapar(v))).collect();
    let r = red::traer(&format!("{LRCLIB}{ruta}?{}", q.join("&")), &[("user-agent", "Spotin"), ("accept", "application/json")]).ok()?;
    (r.estado == 200).then(|| r.json())
}

fn de_lrclib(p: &Pista) -> Option<Letra> {
    let segundos = p.ms / 1000;
    let datos = vec![("track_name", titulo(&p.nombre)), ("artist_name", p.artistas.first().map(|a| a.nombre.clone()).unwrap_or_default())];
    let mut exacta = datos.clone();
    exacta.push(("album_name", p.album.nombre.clone()));
    exacta.push(("duration", if segundos > 0 { segundos.to_string() } else { String::new() }));
    if let Some(l) = traer("get", &exacta).as_ref().and_then(convertir) {
        return Some(l);
    }
    let v = traer("search", &datos)?;
    let buenas: Vec<&Value> = v.as_array()?.iter().filter(|x| segundos == 0 || (x["duration"].as_f64().unwrap_or(0.0) - segundos as f64).abs() <= 4.0).collect();
    buenas.iter().find(|x| x["syncedLyrics"].as_str().is_some_and(|t| !t.is_empty())).or(buenas.first()).and_then(|x| convertir(x))
}

pub fn letra(p: &Pista) -> Option<Letra> {
    spotify::letra(&p.id).ok().flatten().or_else(|| de_lrclib(p))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_marcas_de_tiempo() {
        let l = leer_lrc("[ar:Alguien]\n[00:12.50] Hola\n[00:01.00][00:20.00]Coro\n");
        assert_eq!(l, vec![(1000, "Coro".into()), (12500, "Hola".into()), (20000, "Coro".into())]);
    }

    #[test]
    fn limpia_el_titulo() {
        assert_eq!(titulo("Song (feat. X)"), "Song");
        assert_eq!(titulo("Song - 2011 Remaster"), "Song");
        assert_eq!(titulo("Canción (parte 2)"), "Canción (parte 2)");
    }
}

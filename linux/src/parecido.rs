//! Cuánto se parece un resultado de YouTube a una canción de Spotify (de 0 a 1). Sale de
//! SpotifyMapper.kt, con acentos y alfabetos que no son el latino.
use crate::spotify::Pista;
use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Debug, Default)]
pub struct Candidato {
    pub video: String,
    pub titulo: String,
    pub artista: String,
    pub segundos: u32,
}

fn sin_tildes(t: &str) -> String {
    t.nfd().filter(|c| !unicode_normalization::char::is_combining_mark(*c)).collect::<String>().nfc().collect()
}

/// Quita los paréntesis y corchetes que cumplan la condición.
fn quitar_parentesis(t: &str, sobra: impl Fn(&str) -> bool) -> String {
    let mut s = String::with_capacity(t.len());
    let mut resto = t;
    while let Some(i) = resto.find(['(', '[']) {
        s.push_str(&resto[..i]);
        resto = &resto[i..];
        match resto.find([')', ']']) {
            Some(f) if sobra(&resto[1..f]) => {
                s.push(' ');
                resto = &resto[f + 1..];
            }
            Some(_) | None => {
                s.push(' ');
                resto = &resto[1..];
            }
        }
    }
    s.push_str(resto);
    s
}

pub fn normal(texto: &str) -> String {
    let t = sin_tildes(&texto.to_lowercase());
    let invita = |d: &str| ["feat", "ft.", "ft ", "with ", "con ", "prod"].iter().any(|p| d.starts_with(p));
    let t = quitar_parentesis(&t, |d| invita(d) || d.contains("remaster"));
    let t = match t.find(" feat") {
        Some(i) if t[i + 5..].starts_with(['.', ' ']) => t[..i].to_string(),
        _ => t,
    };
    // «Canción - Remastered 2011»
    let t = match t.rfind(" - ") {
        Some(i) if t[i..].contains("remaster") => t[..i].to_string(),
        _ => t,
    };
    let limpio: String = t.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    limpio.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pares(t: &str) -> HashSet<(char, char)> {
    t.chars().zip(t.chars().skip(1)).collect()
}

fn semejanza(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let (pa, pb) = (pares(a), pares(b));
    if pa.is_empty() || pb.is_empty() {
        return 0.0;
    }
    2.0 * pa.intersection(&pb).count() as f64 / (pa.len() + pb.len()) as f64
}

/// Palabras que hacen de una canción otra distinta.
const VERSIONES: &[&str] = &[
    "live", "en vivo", "en directo", "directo", "remix", "karaoke", "cover", "instrumental", "acustico", "acustica", "acoustic", "sped up", "slowed", "nightcore", "8d",
    "tribute", "reverb", "demo", "edit",
];

fn versiones(t: &str) -> HashSet<&'static str> {
    let limpio: String = sin_tildes(&t.to_lowercase()).chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let t = format!(" {} ", limpio.split_whitespace().collect::<Vec<_>>().join(" "));
    VERSIONES.iter().copied().filter(|v| t.contains(&format!(" {v} "))).collect()
}

fn por_duracion(ms: u32, segundos: u32) -> f64 {
    if ms == 0 || segundos == 0 {
        return 0.5;
    }
    match (ms as f64 / 1000.0 - segundos as f64).abs() {
        d if d <= 2.0 => 1.0,
        d if d <= 5.0 => 0.8,
        d if d <= 10.0 => 0.5,
        d if d <= 30.0 => 0.2,
        _ => 0.0,
    }
}

fn dentro(donde: &str, que: &str) -> bool {
    !que.is_empty() && format!(" {donde} ").contains(&format!(" {que} "))
}

pub fn nota(p: &Pista, c: &Candidato) -> f64 {
    let (titulo, suyo) = (normal(&p.nombre), normal(&c.titulo));
    let mut t = semejanza(&titulo, &suyo);
    // Uno dentro del otro: «Malamente - Cap. 1» y «Malamente»
    if t < 0.9 && (suyo.starts_with(&format!("{titulo} ")) || titulo.starts_with(&format!("{suyo} "))) {
        t = t.max(0.86);
    }
    let su_artista = normal(&c.artista);
    let mut a = 0f64;
    for (i, x) in p.artistas.iter().enumerate() {
        let n = normal(&x.nombre);
        let s = if dentro(&su_artista, &n) { 1.0 } else { semejanza(&n, &su_artista) };
        a = a.max(if i == 0 { s } else { s * 0.9 });
    }
    // En los vídeos el artista va a menudo en el título: «Artista - Canción»
    let principal = p.artistas.first().map(|x| normal(&x.nombre)).unwrap_or_default();
    if a < 0.6 && dentro(&suyo, &principal) && dentro(&suyo, &titulo) {
        a = 0.9;
        t = t.max(0.85);
    }
    let (mias, suyas) = (versiones(&p.nombre), versiones(&c.titulo));
    let resta = suyas.difference(&mias).count() as f64 * 0.25 + mias.difference(&suyas).count() as f64 * 0.12;
    (t * 0.45 + a * 0.35 + por_duracion(p.ms, c.segundos) * 0.2 - resta.min(0.4)).max(0.0)
}

pub fn elegir(p: &Pista, lista: Vec<Candidato>) -> Option<(f64, Candidato)> {
    let mut mejor: Option<(f64, Candidato)> = None;
    for c in lista {
        let n = nota(p, &c);
        if mejor.as_ref().is_none_or(|m| n > m.0) {
            mejor = Some((n, c));
        }
    }
    mejor
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::spotify::Quien;

    fn p(nombre: &str, artista: &str, s: u32) -> Pista {
        Pista { nombre: nombre.into(), artistas: vec![Quien { id: String::new(), nombre: artista.into() }], ms: s * 1000, ..Default::default() }
    }
    fn c(titulo: &str, artista: &str, segundos: u32) -> Candidato {
        Candidato { video: String::new(), titulo: titulo.into(), artista: artista.into(), segundos }
    }

    #[test]
    fn la_misma_gana_a_la_version() {
        let x = p("Hotel California - 2013 Remaster", "Eagles", 391);
        assert!(nota(&x, &c("Hotel California (2013 Remaster)", "Eagles", 391)) > 0.95);
        assert!(nota(&x, &c("Hotel California (Live)", "Eagles", 430)) < 0.8);
        assert!(nota(&x, &c("Hotel California (Karaoke Version)", "Sing King", 391)) < 0.6);
    }

    #[test]
    fn con_tildes_y_otros_alfabetos() {
        assert!(nota(&p("Jóga", "Björk", 305), &c("Joga", "Bjork", 305)) > 0.97);
        assert!(nota(&p("アイドル", "YOASOBI", 213), &c("アイドル", "YOASOBI", 213)) > 0.97);
        assert!(nota(&p("アイドル", "YOASOBI", 213), &c("怪物", "YOASOBI", 206)) < 0.65);
    }

    #[test]
    fn el_directo_pide_directo() {
        let x = p("Hotel California - Live On MTV, 1994", "Eagles", 432);
        assert!(nota(&x, &c("Hotel California (Live On MTV, 1994)", "Eagles", 432)) > nota(&x, &c("Hotel California", "Eagles", 391)));
    }

    #[test]
    fn el_artista_en_el_titulo() {
        assert!(nota(&p("Suerte", "Grupo Raro", 200), &c("Grupo Raro - Suerte (Vídeo Oficial)", "SelloCanal", 201)) > 0.72);
    }
}

//! Lo que Spotin le pide a Spotify, ya convertido a lo que enseña la interfaz.
use crate::red::{self, Respuesta};
use crate::sesion;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const GQL: &str = "https://api-partner.spotify.com/pathfinder/v2/query";
const API: &str = "https://api.spotify.com/v1/";
const SPCLIENT: &str = "https://spclient.wg.spotify.com/";

// ── Lo que se enseña ────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Foto {
    pub chica: String,
    pub media: String,
    pub grande: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quien {
    pub id: String,
    pub nombre: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pista {
    pub id: String,
    pub nombre: String,
    pub artistas: Vec<Quien>,
    pub album: Quien,
    pub foto: Foto,
    pub ms: u32,
    pub explicita: bool,
    pub reproducciones: u64,
    pub numero: u32,
    pub sonable: bool,
    pub uid: String,
    pub fecha: String,
}

impl Pista {
    pub fn uri(&self) -> String {
        format!("spotify:track:{}", self.id)
    }
    pub fn quienes(&self) -> String {
        self.artistas.iter().map(|a| a.nombre.as_str()).collect::<Vec<_>>().join(", ")
    }
    pub fn a_json(&self) -> Value {
        json!({ "id": self.id, "n": self.nombre, "a": self.artistas.iter().map(|a| json!([a.id, a.nombre])).collect::<Vec<_>>(),
            "ai": self.album.id, "an": self.album.nombre, "f": [self.foto.chica, self.foto.media, self.foto.grande], "ms": self.ms, "e": self.explicita, "nu": self.numero })
    }
    pub fn de_json(v: &Value) -> Option<Pista> {
        let t = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let p = Pista {
            id: t(&v["id"]),
            nombre: t(&v["n"]),
            artistas: v["a"].as_array()?.iter().map(|a| Quien { id: t(&a[0]), nombre: t(&a[1]) }).collect(),
            album: Quien { id: t(&v["ai"]), nombre: t(&v["an"]) },
            foto: Foto { chica: t(&v["f"][0]), media: t(&v["f"][1]), grande: t(&v["f"][2]) },
            ms: v["ms"].as_u64().unwrap_or(0) as u32,
            explicita: v["e"].as_bool().unwrap_or(false),
            numero: v["nu"].as_u64().unwrap_or(0) as u32,
            sonable: true,
            ..Default::default()
        };
        (!p.id.is_empty()).then_some(p)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tipo {
    #[default]
    Lista,
    Album,
    Artista,
    Gustos,
    Pista,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cosa {
    pub tipo: Tipo,
    pub id: String,
    pub nombre: String,
    pub detalle: String,
    pub dueno: String,
    pub artistas: Vec<Quien>,
    pub ano: u32,
    pub clase: String,
    pub foto: Foto,
    pub color: u32,
    pub fijado: bool,
    pub cuantas: u32,
    pub anadido: String,
    pub pista: Option<Arc<Pista>>,
}

impl Cosa {
    pub fn uri(&self) -> String {
        match self.tipo {
            Tipo::Lista => format!("spotify:playlist:{}", self.id),
            Tipo::Album => format!("spotify:album:{}", self.id),
            Tipo::Artista => format!("spotify:artist:{}", self.id),
            Tipo::Gustos => "spotify:collection:tracks".into(),
            Tipo::Pista => format!("spotify:track:{}", self.id),
        }
    }
    pub fn gustos() -> Cosa {
        Cosa { tipo: Tipo::Gustos, id: "gustos".into(), nombre: "Canciones que te gustan".into(), fijado: true, ..Default::default() }
    }
    pub fn de_pista(p: Arc<Pista>) -> Cosa {
        Cosa { tipo: Tipo::Pista, id: p.id.clone(), nombre: p.nombre.clone(), artistas: p.artistas.clone(), foto: p.foto.clone(), pista: Some(p), ..Default::default() }
    }
    pub fn clase_larga(&self) -> &'static str {
        match self.clase.as_str() {
            "single" => "Sencillo",
            "ep" => "EP",
            "compilation" => "Recopilatorio",
            _ => "Álbum",
        }
    }
    /// Lo que va debajo del nombre en una tarjeta.
    pub fn debajo(&self, con_ano: bool) -> String {
        match self.tipo {
            Tipo::Artista => "Artista".into(),
            Tipo::Gustos => "Lista".into(),
            Tipo::Lista => self.detalle.clone(),
            Tipo::Pista => nombres(&self.artistas),
            Tipo::Album if con_ano && self.ano > 0 => format!("{} • {}", self.ano, self.clase_larga()),
            Tipo::Album if !self.artistas.is_empty() && !con_ano => nombres(&self.artistas),
            Tipo::Album => self.clase_larga().into(),
        }
    }
}

pub fn nombres(a: &[Quien]) -> String {
    a.iter().map(|x| x.nombre.as_str()).collect::<Vec<_>>().join(", ")
}

#[derive(Clone, Debug, Default)]
pub struct Seccion {
    pub uri: String,
    pub titulo: String,
    pub atajos: bool,
    pub total: u32,
    pub items: Vec<Cosa>,
}

#[derive(Clone, Debug, Default)]
pub struct Ficha {
    pub cosa: Cosa,
    pub descripcion: String,
    pub dueno_foto: String,
    pub seguidores: u64,
    pub mia: bool,
    pub total: u32,
    pub leidos: u32,
    pub pistas: Vec<Arc<Pista>>,
    pub fecha: String,
    pub copyright: Vec<String>,
    pub mas: Vec<Cosa>,
}

#[derive(Clone, Debug, Default)]
pub struct FichaArtista {
    pub cosa: Cosa,
    pub verificado: bool,
    pub oyentes: u64,
    pub biografia: String,
    pub cabecera: String,
    pub populares: Vec<Arc<Pista>>,
    pub destacados: Vec<Cosa>,
    pub albumes: Vec<Cosa>,
    pub sencillos: Vec<Cosa>,
    pub recopilatorios: Vec<Cosa>,
    pub parecidos: Vec<Cosa>,
    pub aparece: Vec<Cosa>,
}

#[derive(Clone, Debug, Default)]
pub struct Resultados {
    pub mejor: Option<Cosa>,
    pub pistas: Vec<Arc<Pista>>,
    pub albumes: Vec<Cosa>,
    pub artistas: Vec<Cosa>,
    pub listas: Vec<Cosa>,
}

#[derive(Clone, Debug, Default)]
pub struct Categoria {
    pub uri: String,
    pub titulo: String,
    pub color: u32,
    pub foto: String,
}

#[derive(Clone, Debug, Default)]
pub struct Pagina<T> {
    pub total: u32,
    pub leidos: u32,
    pub items: Vec<T>,
}

#[derive(Clone, Debug)]
pub struct Yo {
    pub nombre: String,
    pub foto: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fallo {
    pub estado: u16,
    pub texto: String,
}
impl From<String> for Fallo {
    fn from(texto: String) -> Self {
        Fallo { estado: 0, texto }
    }
}
type R<T> = Result<T, Fallo>;
fn fallo<T>(estado: u16, texto: impl Into<String>) -> R<T> {
    Err(Fallo { estado, texto: texto.into() })
}

// ── Identificadores de las consultas ────────────────────────────────────────

/// Los de la web de Spotify del 24-11-2026. Si deja de aceptar uno, se vuelven a leer de la web.
const CONSULTAS: &[(&str, &str)] = &[
    ("profileAttributes", "08ffb4730af3746e04a8301396f20875dbbce10c75243803091a9274eacc8ac0"),
    ("libraryV3", "390c78e5b951029bad359785e69b07b536a509c581cbcd0aded5e5067f187455"),
    ("fetchPlaylist", "21ea11a6ac75a5f3e01fd365d29c18e0a4a8b7dc09f89bbb5d73910190c6acaf"),
    ("fetchLibraryTracks", "087278b20b743578a6262c2b0b4bcd20d879c503cc359a2285baf083ef944240"),
    ("searchDesktop", "eef7cc54888d91bdd6802623477873caa3948ae173a0c34fd86827b267e94c03"),
    ("searchTracks", "b02683192a98dde7966b5e6655a79eeb62713eab703eda9902c932818dd52751"),
    ("searchArtists", "7bf95d754fdbe32c8b161fbbe54d1ae50974900df4dce4c8f1afcbcad153224d"),
    ("searchAlbums", "202cb3305e31e5a0767ba7925f28bd728cf8f8b0217e6da43909056071cd70e9"),
    ("searchPlaylists", "d520014e748f9ea44f7707d8df1819867ac1205e8b7f3e28f22fe5fc858921b1"),
    ("queryArtistOverview", "1ac33ddab5d39a3a9c27802774e6d78b9405cc188c6f75aed007df2a32737c72"),
    ("queryArtistDiscographyAll", "5e07d323febb57b4a56a42abbf781490e58764aa45feb6e3dc0591564fc56599"),
    ("getAlbum", "0b6ce3511e1b02e4a40fa95440f992acbe85080eb308af9194322d708fc1914f"),
    ("getTrack", "e7b1bf4e95cb3d733d48b442f93006e9712fd504e8b88d7a82e6e3bac9306a6b"),
    ("addToPlaylist", "b907ad6b088d5bf7680fa81198996d58398c2d55dfcdf59fcc959e0be98a418a"),
    ("removeFromPlaylist", "b907ad6b088d5bf7680fa81198996d58398c2d55dfcdf59fcc959e0be98a418a"),
    ("addToLibrary", "896ebcb47815681340860d121cb5d494e157e2a78d3950385cd54e0393c67148"),
    ("removeFromLibrary", "896ebcb47815681340860d121cb5d494e157e2a78d3950385cd54e0393c67148"),
    ("home", "5fb7da7a03ee2776c0670856609cb85a189a3cecc36cc160b91cde79063b9cf1"),
    ("homeSection", "5fb7da7a03ee2776c0670856609cb85a189a3cecc36cc160b91cde79063b9cf1"),
    ("internalLinkRecommenderTrack", "642923b2e705fceb9984697c1620fecd42615fd8b116b8a9faf2786b389d3e4a"),
    ("browseAll", "dbd8b55e09a58afc52eab438bc228ba28fd72ac2f2148c6c26354980e4579001"),
    ("browsePage", "f5c4e6d668f5716464a231c1cc8b22c1cbf6ad68b09929fd7de813a30581298b"),
    ("areEntitiesInLibrary", "134337999233cc6fdd6b1e6dbf94841409f04a946c5c7b744b09ba0dfe5a85ed"),
];

fn nuevas() -> &'static Mutex<HashMap<String, String>> {
    static M: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    M.get_or_init(|| {
        let v: Value = std::fs::read(crate::ajustes::datos().join("consultas.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        Mutex::new(v.as_object().map(|o| o.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()).unwrap_or_default())
    })
}

fn identificador(nombre: &str) -> String {
    if let Some(h) = nuevas().lock().unwrap().get(nombre) {
        return h.clone();
    }
    CONSULTAS.iter().find(|(n, _)| *n == nombre).map(|(_, h)| h.to_string()).unwrap_or_default()
}

/// Vuelve a leer los identificadores de la web de Spotify que haya ahora.
fn releer(web: &str) -> bool {
    if !web.starts_with("https://open.spotifycdn.com/") {
        return false;
    }
    let Ok(r) = red::traer(web, &[("user-agent", red::NAVEGADOR)]) else { return false };
    let principal = r.texto();
    let consulta = regex_lite::Regex::new(r#""([A-Za-z0-9_]+)","(?:query|mutation)","([0-9a-f]{64})""#).unwrap();
    let mut mapa = HashMap::new();
    let mut apuntar = |t: &str| {
        for c in consulta.captures_iter(t) {
            if CONSULTAS.iter().any(|(n, _)| *n == &c[1]) {
                mapa.insert(c[1].to_string(), c[2].to_string());
            }
        }
    };
    apuntar(&principal);
    let base = &web[..web.rfind('/').unwrap_or(0) + 1];
    // Los demás trozos se llaman «nombre.huella.js»; el principal lleva las dos tablas
    for trozo in ["xpui-routes-search", "xpui-routes-artist", "xpui-routes-track-v2", "browse-v2"] {
        let id = regex_lite::Regex::new(&format!(r#"(\d+):"{trozo}""#)).unwrap();
        let Some(n) = id.captures(&principal).map(|c| c[1].to_string()) else { continue };
        let huella = regex_lite::Regex::new(&format!(r#"[{{,]{n}:"([0-9a-f]{{8}})""#)).unwrap();
        let Some(h) = huella.captures(&principal).map(|c| c[1].to_string()) else { continue };
        if let Ok(r) = red::traer(&format!("{base}{trozo}.{h}.js"), &[("user-agent", red::NAVEGADOR)]) {
            apuntar(&r.texto());
        }
    }
    if mapa.is_empty() {
        return false;
    }
    let mut m = nuevas().lock().unwrap();
    m.extend(mapa);
    let v = json!(*m);
    drop(m);
    let _ = crate::ajustes::escribir(&crate::ajustes::datos().join("consultas.json"), v.to_string().as_bytes());
    true
}

// ── Peticiones ──────────────────────────────────────────────────────────────

fn pedir(url: &str, cuerpo: Option<&str>) -> R<Respuesta> {
    let mut forzar = false;
    for intento in 0..4u64 {
        let k = sesion::llaves(forzar)?;
        let mut cab = vec![
            ("authorization", k.autorizacion.as_str()),
            ("client-token", k.cliente.as_str()),
            ("app-platform", "WebPlayer"),
            ("spotify-app-version", k.version.as_str()),
            ("accept", "application/json"),
            ("accept-language", "es"),
            ("user-agent", red::NAVEGADOR),
            ("origin", "https://open.spotify.com"),
            ("referer", "https://open.spotify.com/"),
        ];
        let r = match cuerpo {
            Some(c) => {
                cab.push(("content-type", "application/json;charset=UTF-8"));
                red::enviar(url, &cab, c)?
            }
            None => red::traer(url, &cab)?,
        };
        match r.estado {
            401 if !forzar => forzar = true,
            429 if intento < 3 => {
                forzar = false;
                std::thread::sleep(Duration::from_secs(r.esperar.unwrap_or(2 * (intento + 1)).min(8)));
            }
            // Un tropiezo suyo: casi siempre va a la segunda
            500..=599 if intento < 2 => std::thread::sleep(Duration::from_millis(500 + 700 * intento)),
            _ => return Ok(r),
        }
    }
    fallo(429, "Spotify pide ir más despacio. Prueba en un momento.")
}

fn gql(operacion: &str, variables: Value) -> R<Value> {
    for intento in 0..2 {
        let cuerpo = json!({ "variables": variables, "operationName": operacion,
            "extensions": { "persistedQuery": { "version": 1, "sha256Hash": identificador(operacion) } } });
        let r = pedir(GQL, Some(&cuerpo.to_string()))?;
        let mut v = r.json();
        let error = v["errors"][0]["message"].as_str().unwrap_or_default().to_string();
        if r.estado == 412 || error.contains("PersistedQueryNotFound") || r.cuerpo.starts_with(b"PersistedQueryNotFound") {
            let web = sesion::llaves(false)?.web;
            if intento == 0 && releer(&web) {
                continue;
            }
            return fallo(412, format!("Spotify ha cambiado «{operacion}»"));
        }
        if r.estado != 200 {
            return fallo(r.estado, format!("Spotify ha contestado {} a «{operacion}»", r.estado));
        }
        if !v["data"].is_object() {
            return fallo(500, if error.is_empty() { "Spotify no ha mandado nada".into() } else { error });
        }
        return Ok(v["data"].take());
    }
    fallo(412, "Spotify ha cambiado")
}

// ── Conversión ──────────────────────────────────────────────────────────────

fn en<'a>(v: &'a Value, ruta: &str) -> &'a Value {
    v.pointer(ruta).unwrap_or(&Value::Null)
}
fn t(v: &Value, ruta: &str) -> String {
    en(v, ruta).as_str().unwrap_or_default().to_string()
}
fn varios<'a>(v: &'a Value, ruta: &str) -> &'a [Value] {
    en(v, ruta).as_array().map(|a| a.as_slice()).unwrap_or(&[])
}
fn num(v: &Value, ruta: &str) -> u64 {
    let x = en(v, ruta);
    x.as_u64().or_else(|| x.as_str().and_then(|s| s.parse().ok())).unwrap_or(0)
}
fn id(uri: &str) -> String {
    uri.rsplit(':').next().unwrap_or_default().to_string()
}
fn tipo(uri: &str) -> &str {
    uri.split(':').nth(1).unwrap_or_default()
}

fn foto(fuentes: &Value) -> Foto {
    let mut l: Vec<(u64, &str)> = fuentes
        .as_array()
        .map(|a| a.iter().filter_map(|f| Some((f["width"].as_u64().or(f["maxWidth"].as_u64()).unwrap_or(0), f["url"].as_str()?))).collect())
        .unwrap_or_default();
    if l.is_empty() {
        return Foto::default();
    }
    // Sin medidas, Spotify las manda de la mejor a la peor
    if l.iter().all(|x| x.0 == 0) {
        let u = l[0].1.to_string();
        return Foto { chica: u.clone(), media: u.clone(), grande: u };
    }
    l.sort();
    let de = |m: u64| l.iter().find(|x| x.0 >= m).unwrap_or(l.last().unwrap()).1.to_string();
    Foto { chica: de(64), media: de(250), grande: l.last().unwrap().1.to_string() }
}

pub fn color_hex(h: &str) -> u32 {
    u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0) & 0xff_ffff
}
fn color(v: &Value) -> u32 {
    let c = t(v, "/extractedColors/colorDark/hex");
    color_hex(if c.is_empty() { en(v, "/extractedColors/colorRaw/hex").as_str().unwrap_or("") } else { &c })
}

/// Las descripciones llegan como HTML.
pub fn limpio(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    let mut dentro = false;
    for c in texto.chars() {
        match c {
            '<' => dentro = true,
            '>' if dentro => dentro = false,
            c if !dentro => s.push(c),
            _ => {}
        }
    }
    let mut r = String::with_capacity(s.len());
    let mut resto = s.as_str();
    while let Some(i) = resto.find('&') {
        r.push_str(&resto[..i]);
        resto = &resto[i..];
        let fin = resto.char_indices().take(10).find(|(_, c)| *c == ';').map(|(n, _)| n);
        let cambio = fin.and_then(|f| {
            let e = &resto[1..f];
            let c = match e {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => e.strip_prefix("#x").or(e.strip_prefix("#X")).and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| e.strip_prefix('#').and_then(|n| n.parse().ok())).and_then(char::from_u32),
            };
            c.map(|c| (c, f + 1))
        });
        match cambio {
            Some((c, n)) => {
                r.push(c);
                resto = &resto[n..];
            }
            None => {
                r.push('&');
                resto = &resto[1..];
            }
        }
    }
    r.push_str(resto);
    r.trim().to_string()
}

fn quienes(v: &Value) -> Vec<Quien> {
    v["items"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|x| Quien { id: id(x["uri"].as_str().unwrap_or("")), nombre: x["profile"]["name"].as_str().or(x["name"].as_str()).unwrap_or("").to_string() })
                .filter(|q| !q.nombre.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

struct Extra<'a> {
    uri: &'a str,
    album: Option<(&'a Quien, &'a Foto)>,
    uid: &'a str,
    fecha: &'a str,
}
const NADA: Extra = Extra { uri: "", album: None, uid: "", fecha: "" };

fn pista(d: &Value, x: Extra) -> Option<Arc<Pista>> {
    let uri = if !x.uri.is_empty() { x.uri } else { d["uri"].as_str().or(d["_uri"].as_str()).unwrap_or("") };
    let nombre = d["name"].as_str()?;
    if tipo(uri) != "track" || nombre.is_empty() {
        return None;
    }
    let (album, fotos) = match x.album {
        Some((a, f)) => (a.clone(), f.clone()),
        None => (
            Quien { id: id(en(d, "/albumOfTrack/uri").as_str().unwrap_or("")), nombre: t(d, "/albumOfTrack/name") },
            foto(en(d, "/albumOfTrack/coverArt/sources")),
        ),
    };
    let mut artistas = quienes(&d["artists"]);
    if artistas.is_empty() {
        artistas = quienes(&d["firstArtist"]);
        artistas.extend(quienes(&d["otherArtists"]));
    }
    let ms = [num(d, "/duration/totalMilliseconds"), num(d, "/trackDuration/totalMilliseconds"), num(d, "/durationMs")].into_iter().find(|n| *n > 0).unwrap_or(0);
    Some(Arc::new(Pista {
        id: id(uri),
        nombre: nombre.to_string(),
        artistas,
        album,
        foto: fotos,
        ms: ms as u32,
        explicita: en(d, "/contentRating/label") == "EXPLICIT",
        reproducciones: num(d, "/playcount"),
        numero: num(d, "/trackNumber") as u32,
        sonable: en(d, "/playability/playable") != &Value::Bool(false),
        uid: x.uid.to_string(),
        fecha: x.fecha.to_string(),
    }))
}

fn cosa(d: &Value, uri: &str) -> Option<Cosa> {
    let uri = if !uri.is_empty() { uri } else { d["uri"].as_str().or(d["_uri"].as_str()).unwrap_or("") };
    match tipo(uri) {
        "playlist" => {
            let img = en(d, "/images/items/0");
            let dueno = t(d, "/ownerV2/data/name");
            let detalle = limpio(d["description"].as_str().unwrap_or(""));
            Some(Cosa {
                tipo: Tipo::Lista,
                id: id(uri),
                nombre: t(d, "/name"),
                detalle: if !detalle.is_empty() { detalle } else if dueno.is_empty() { String::new() } else { format!("De {dueno}") },
                dueno,
                foto: foto(&img["sources"]),
                color: color(img),
                ..Default::default()
            })
        }
        "album" => Some(Cosa {
            tipo: Tipo::Album,
            id: id(uri),
            nombre: t(d, "/name"),
            clase: d["type"].as_str().or(d["albumType"].as_str()).unwrap_or("").to_lowercase(),
            artistas: quienes(&d["artists"]),
            ano: {
                let a = num(d, "/date/year") as u32;
                if a > 0 { a } else { t(d, "/date/isoString").get(..4).and_then(|s| s.parse().ok()).unwrap_or(0) }
            },
            foto: foto(en(d, "/coverArt/sources")),
            color: color(&d["coverArt"]),
            ..Default::default()
        }),
        "artist" => Some(Cosa {
            tipo: Tipo::Artista,
            id: id(uri),
            nombre: d["profile"]["name"].as_str().or(d["name"].as_str()).unwrap_or("").to_string(),
            foto: foto(en(d, "/visuals/avatarImage/sources")),
            color: color(en(d, "/visuals/avatarImage")),
            ..Default::default()
        }),
        "track" => pista(d, Extra { uri, ..NADA }).map(Cosa::de_pista),
        "collection" => Some(Cosa::gustos()),
        _ if uri.ends_with(":collection") => Some(Cosa::gustos()),
        _ => None,
    }
}

/// Una tarjeta que llega envuelta en «…ResponseWrapper».
fn envuelta(w: &Value) -> Option<Cosa> {
    let c = if w["content"].is_object() { &w["content"] } else if w["item"].is_object() { &w["item"] } else { w };
    let d = if c["data"].is_object() { &c["data"] } else { c };
    let uri = [&c["_uri"], &c["uri"], &d["uri"], &w["uri"]].into_iter().find_map(|x| x.as_str()).unwrap_or("");
    cosa(d, uri)
}

fn seccion(s: &Value) -> Seccion {
    let titulo = ["/data/title/transformedLabel", "/data/title/translatedBaseText", "/data/title/text"].into_iter().map(|r| t(s, r)).find(|x| !x.is_empty()).unwrap_or_default();
    Seccion {
        uri: t(s, "/uri"),
        titulo,
        atajos: en(s, "/data/__typename") == "HomeShortsSectionData",
        total: num(s, "/sectionItems/totalCount") as u32,
        items: varios(s, "/sectionItems/items").iter().filter_map(envuelta).collect(),
    }
}

// ── Cuenta y biblioteca ─────────────────────────────────────────────────────

pub fn yo() -> R<Option<Yo>> {
    if !sesion::llaves(false)?.con_cuenta {
        return Ok(None);
    }
    let d = gql("profileAttributes", json!({}))?;
    let p = en(&d, "/me/profile");
    if !p.is_object() {
        return Ok(None);
    }
    let nombre = p["name"].as_str().or(p["username"].as_str()).unwrap_or("").to_string();
    Ok(Some(Yo { nombre, foto: foto(en(p, "/avatar/sources")).chica }))
}

pub fn biblioteca(desde: u32) -> R<Pagina<Cosa>> {
    let d = gql("libraryV3", json!({ "filters": [], "order": null, "textFilter": "", "features": ["LIKED_SONGS"], "limit": 50, "offset": desde,
        "flatten": true, "expandedFolders": [], "folderUri": null, "includeFoldersWhenFlattening": false }))?;
    let l = en(&d, "/me/libraryV3");
    if !l.is_object() {
        return fallo(401, "Hay que entrar en Spotify");
    }
    let items = varios(l, "/items");
    Ok(Pagina {
        total: num(l, "/totalCount") as u32,
        leidos: items.len() as u32,
        items: items
            .iter()
            .filter_map(|i| {
                let w = &i["item"];
                let mut c = cosa(&w["data"], w["_uri"].as_str().unwrap_or(""))?;
                c.anadido = t(i, "/addedAt/isoString");
                c.fijado = i["pinned"].as_bool().unwrap_or(false);
                c.cuantas = num(w, "/data/count") as u32;
                Some(c)
            })
            .collect(),
    })
}

pub fn gustos(desde: u32) -> R<Ficha> {
    let d = gql("fetchLibraryTracks", json!({ "offset": desde, "limit": 50 }))?;
    let l = en(&d, "/me/library/tracks");
    if !l.is_object() {
        return fallo(401, "Entra en Spotify para ver tus canciones");
    }
    let items = varios(l, "/items");
    Ok(Ficha {
        cosa: Cosa::gustos(),
        total: num(l, "/totalCount") as u32,
        leidos: items.len() as u32,
        pistas: items
            .iter()
            .filter_map(|i| pista(en(i, "/track/data"), Extra { uri: en(i, "/track/_uri").as_str().unwrap_or(""), fecha: en(i, "/addedAt/isoString").as_str().unwrap_or(""), ..NADA }))
            .collect(),
        ..Default::default()
    })
}

pub fn guardados(uris: &[String]) -> R<Vec<(String, bool)>> {
    let mut s = Vec::new();
    for trozo in uris.chunks(50) {
        let d = gql("areEntitiesInLibrary", json!({ "uris": trozo }))?;
        for (u, r) in trozo.iter().zip(varios(&d, "/lookup")) {
            s.push((u.clone(), en(r, "/data/saved") == &Value::Bool(true)));
        }
    }
    Ok(s)
}

pub fn guardar(uri: &str, si: bool) -> R<()> {
    gql(if si { "addToLibrary" } else { "removeFromLibrary" }, json!({ "libraryItemUris": [uri] })).map(|_| ())
}

// ── Listas, álbumes y artistas ──────────────────────────────────────────────

pub fn lista(cual: &str, desde: u32) -> R<Ficha> {
    let d = gql("fetchPlaylist", json!({ "uri": format!("spotify:playlist:{cual}"), "offset": desde, "limit": 100, "enableWatchFeedEntrypoint": false }))?;
    let p = &d["playlistV2"];
    if !p["content"].is_object() {
        return fallo(404, "Esta lista ya no existe");
    }
    let items = varios(p, "/content/items");
    let descripcion = limpio(p["description"].as_str().unwrap_or(""));
    Ok(Ficha {
        cosa: Cosa {
            tipo: Tipo::Lista,
            id: cual.into(),
            nombre: t(p, "/name"),
            dueno: t(p, "/ownerV2/data/name"),
            foto: foto(en(p, "/images/items/0/sources")),
            color: color(en(p, "/images/items/0")),
            ..Default::default()
        },
        descripcion,
        dueno_foto: foto(en(p, "/ownerV2/data/avatar/sources")).chica,
        seguidores: num(p, "/followers"),
        mia: en(p, "/currentUserCapabilities/canEditItems") == &Value::Bool(true),
        total: num(p, "/content/totalCount") as u32,
        leidos: items.len() as u32,
        pistas: items
            .iter()
            .filter_map(|i| {
                pista(en(i, "/itemV2/data"), Extra {
                    uri: en(i, "/itemV2/_uri").as_str().unwrap_or(""),
                    uid: i["uid"].as_str().unwrap_or(""),
                    fecha: en(i, "/addedAt/isoString").as_str().unwrap_or(""),
                    ..NADA
                })
            })
            .collect(),
        ..Default::default()
    })
}

pub fn crear_lista(nombre: &str) -> R<String> {
    let r = pedir(&format!("{API}me/playlists"), Some(&json!({ "name": nombre, "public": false }).to_string()))?;
    let v = r.json();
    match v["id"].as_str() {
        Some(i) if r.estado < 300 => Ok(i.to_string()),
        _ => fallo(r.estado, format!("Spotify no ha podido crear la lista ({})", r.estado)),
    }
}

pub fn anadir_a_lista(cual: &str, uris: &[String]) -> R<()> {
    gql("addToPlaylist", json!({ "playlistUri": format!("spotify:playlist:{cual}"), "playlistItemUris": uris,
        "newPosition": { "moveType": "BOTTOM_OF_PLAYLIST", "fromUid": null } }))
    .map(|_| ())
}

pub fn quitar_de_lista(cual: &str, uid: &str) -> R<()> {
    gql("removeFromPlaylist", json!({ "playlistUri": format!("spotify:playlist:{cual}"), "uids": [uid] })).map(|_| ())
}

pub fn album(cual: &str, desde: u32) -> R<Ficha> {
    let d = gql("getAlbum", json!({ "uri": format!("spotify:album:{cual}"), "locale": "", "offset": desde, "limit": 50 }))?;
    let a = &d["albumUnion"];
    let Some(nombre) = a["name"].as_str() else { return fallo(404, "Este álbum ya no está") };
    let fotos = foto(en(a, "/coverArt/sources"));
    let propio = Quien { id: cual.into(), nombre: nombre.into() };
    let caja = if a["tracksV2"].is_object() { &a["tracksV2"] } else { &a["tracks"] };
    let items = varios(caja, "/items");
    let total = num(caja, "/totalCount") as u32;
    Ok(Ficha {
        dueno_foto: foto(en(a, "/artists/items/0/visuals/avatarImage/sources")).chica,
        total: if total > 0 { total } else { items.len() as u32 },
        leidos: items.len() as u32,
        pistas: items.iter().filter_map(|i| pista(&i["track"], Extra { album: Some((&propio, &fotos)), uid: i["uid"].as_str().unwrap_or(""), ..NADA })).collect(),
        fecha: t(a, "/date/isoString"),
        copyright: varios(a, "/copyright/items")
            .iter()
            .map(|c| format!("{} {}", if c["type"] == "P" { "℗" } else { "©" }, c["text"].as_str().unwrap_or("").trim_start_matches(['©', '℗', ' '])))
            .collect(),
        mas: varios(a, "/moreAlbumsByArtist/items/0/discography/popularReleasesAlbums/items").iter().filter_map(|x| cosa(x, "")).filter(|c| c.id != cual).collect(),
        cosa: Cosa {
            tipo: Tipo::Album,
            id: cual.into(),
            nombre: nombre.into(),
            clase: a["type"].as_str().unwrap_or("").to_lowercase(),
            artistas: quienes(&a["artists"]),
            foto: fotos,
            color: color(&a["coverArt"]),
            ..Default::default()
        },
        ..Default::default()
    })
}

fn publicacion(e: &Value, de: Option<&Quien>) -> Option<Cosa> {
    let r = en(e, "/releases/items/0");
    let mut c = cosa(if r.is_object() { r } else { e }, "")?;
    if c.artistas.is_empty() {
        c.artistas.extend(de.cloned());
    }
    Some(c)
}

pub fn artista(cual: &str) -> R<FichaArtista> {
    let d = gql("queryArtistOverview", json!({ "uri": format!("spotify:artist:{cual}"), "locale": "", "preReleaseV2": false }))?;
    let a = &d["artistUnion"];
    if !a["profile"].is_object() {
        return fallo(404, "Este artista ya no está");
    }
    let el = Quien { id: cual.into(), nombre: t(a, "/profile/name") };
    let grupo = |g: &str| -> Vec<Cosa> { varios(a, &format!("/discography/{g}/items")).iter().filter_map(|e| publicacion(e, Some(&el))).collect() };
    let cab = foto(en(a, "/headerImage/data/sources")).grande;
    let col = [color(en(a, "/visuals/headerImage")), color(en(a, "/visuals/avatarImage"))].into_iter().find(|c| *c > 0).unwrap_or(0);
    Ok(FichaArtista {
        verificado: en(a, "/profile/verified") == &Value::Bool(true),
        oyentes: num(a, "/stats/monthlyListeners"),
        biografia: limpio(en(a, "/profile/biography/text").as_str().unwrap_or("")),
        cabecera: if cab.is_empty() { foto(en(a, "/visuals/headerImage/sources")).grande } else { cab },
        populares: varios(a, "/discography/topTracks/items").iter().filter_map(|i| pista(&i["track"], NADA)).collect(),
        destacados: grupo("popularReleasesAlbums"),
        albumes: grupo("albums"),
        sencillos: grupo("singles"),
        recopilatorios: grupo("compilations"),
        parecidos: varios(a, "/relatedContent/relatedArtists/items").iter().filter_map(|x| cosa(x, "")).collect(),
        aparece: varios(a, "/relatedContent/appearsOn/items").iter().filter_map(|e| publicacion(e, None)).collect(),
        cosa: Cosa { tipo: Tipo::Artista, id: cual.into(), nombre: el.nombre.clone(), foto: foto(en(a, "/visuals/avatarImage/sources")), color: col, ..Default::default() },
    })
}

pub fn discografia(cual: &str, desde: u32) -> R<Pagina<Cosa>> {
    let d = gql("queryArtistDiscographyAll", json!({ "uri": format!("spotify:artist:{cual}"), "offset": desde, "limit": 50, "order": "DATE_DESC" }))?;
    let l = en(&d, "/artistUnion/discography/all");
    let items = varios(l, "/items");
    Ok(Pagina { total: num(l, "/totalCount") as u32, leidos: items.len() as u32, items: items.iter().filter_map(|e| publicacion(e, None)).collect() })
}

// ── Inicio, explorar y buscar ───────────────────────────────────────────────

fn zona() -> String {
    std::fs::read_link("/etc/localtime")
        .ok()
        .and_then(|p| p.to_string_lossy().split("zoneinfo/").nth(1).map(String::from))
        .unwrap_or_else(|| "Europe/Madrid".into())
}

pub fn inicio() -> R<Vec<Seccion>> {
    let d = gql("home", json!({ "includeHomeChapterVideoCards": false, "homeEndUserIntegration": "INTEGRATION_WEB_PLAYER", "timeZone": zona(),
        "sp_t": "", "facet": "", "sectionItemsLimit": 10, "includeEpisodeContentRatingsV2": true }))?;
    Ok(varios(&d, "/home/sectionContainer/sections/items").iter().map(seccion).filter(|s| !s.items.is_empty() && (s.atajos || !s.titulo.is_empty())).collect())
}

pub fn seccion_inicio(uri: &str) -> R<Seccion> {
    let d = gql("homeSection", json!({ "uri": uri, "includeHomeChapterVideoCards": false, "homeEndUserIntegration": "INTEGRATION_WEB_PLAYER",
        "timeZone": zona(), "sp_t": "", "sectionItemsOffset": 0, "sectionItemsLimit": 40, "includeEpisodeContentRatingsV2": true }))?;
    Ok(seccion(en(&d, "/homeSections/sections/0")))
}

pub fn explorar() -> R<Vec<Categoria>> {
    let d = gql("browseAll", json!({ "pagePagination": { "offset": 0, "limit": 10 }, "sectionPagination": { "offset": 0, "limit": 99 }, "browseEndUserIntegration": "INTEGRATION_WEB_PLAYER" }))?;
    let fuera = ["dcast", "audiolibro", "concierto", "en directo", "vídeo"]; // Spotin solo toca música
    Ok(varios(&d, "/browseStart/sections/items")
        .iter()
        .flat_map(|s| varios(s, "/sectionItems/items"))
        .filter_map(|i| {
            let c = if en(i, "/content/data/data").is_object() { en(i, "/content/data/data") } else { en(i, "/content/data") };
            let r = &c["cardRepresentation"];
            let titulo = r["title"]["transformedLabel"].as_str().or(r["title"]["text"].as_str())?.to_string();
            let uri = i["uri"].as_str().or(c["uri"].as_str())?.to_string();
            let min = titulo.to_lowercase();
            (uri.starts_with("spotify:page:") && !fuera.iter().any(|f| min.contains(f))).then(|| Categoria {
                uri,
                titulo,
                color: color_hex(r["backgroundColor"]["hex"].as_str().unwrap_or("#333333")),
                foto: t(r, "/artwork/sources/0/url"),
            })
        })
        .collect())
}

pub fn categoria(uri: &str) -> R<(String, u32, Vec<Seccion>)> {
    let d = gql("browsePage", json!({ "uri": uri, "pagePagination": { "offset": 0, "limit": 10 }, "sectionPagination": { "offset": 0, "limit": 10 }, "browseEndUserIntegration": "INTEGRATION_WEB_PLAYER" }))?;
    let b = &d["browse"];
    let titulo = b["header"]["title"]["transformedLabel"].as_str().or(b["header"]["title"]["text"].as_str()).unwrap_or("").to_string();
    Ok((titulo, color_hex(b["header"]["color"]["hex"].as_str().unwrap_or("")), varios(b, "/sections/items").iter().map(seccion).filter(|s| !s.items.is_empty()).collect()))
}

fn buscando(texto: &str, desde: u32, limite: u32) -> Value {
    json!({ "searchTerm": texto, "offset": desde, "limit": limite, "numberOfTopResults": 5, "includeAudiobooks": false, "includeArtistHasConcertsField": false,
        "includePreReleases": false, "includeLocalConcertsField": false, "includeAuthors": false, "includeAlbumPreReleases": false, "includeEpisodeContentRatingsV2": false })
}

fn resultados(s: &Value) -> Resultados {
    let de = |c: &str| -> Vec<Cosa> { varios(s, c).iter().filter_map(envuelta).collect() };
    Resultados {
        mejor: varios(s, "/topResultsV2/itemsV2").iter().find_map(envuelta),
        pistas: varios(s, "/tracksV2/items").iter().filter_map(|i| pista(en(i, "/item/data"), Extra { uri: en(i, "/item/_uri").as_str().unwrap_or(""), ..NADA })).collect(),
        albumes: if s["albumsV2"].is_object() { de("/albumsV2/items") } else { de("/albums/items") },
        artistas: de("/artists/items"),
        listas: de("/playlists/items"),
    }
}

pub fn buscar(texto: &str) -> R<Resultados> {
    Ok(resultados(&gql("searchDesktop", buscando(texto, 0, 10))?["searchV2"]))
}

pub fn buscar_pistas(texto: &str, desde: u32) -> R<Pagina<Arc<Pista>>> {
    let d = gql("searchTracks", buscando(texto, desde, 30))?;
    let s = &d["searchV2"];
    Ok(Pagina { total: num(s, "/tracksV2/totalCount") as u32, leidos: varios(s, "/tracksV2/items").len() as u32, items: resultados(s).pistas })
}

pub fn buscar_cosas(que: &str, texto: &str, desde: u32) -> R<Pagina<Cosa>> {
    let (op, campo) = match que {
        "artistas" => ("searchArtists", "artists"),
        "albumes" => ("searchAlbums", "albumsV2"),
        _ => ("searchPlaylists", "playlists"),
    };
    let d = gql(op, buscando(texto, desde, 30))?;
    let s = &d["searchV2"];
    let r = resultados(s);
    Ok(Pagina {
        total: num(s, &format!("/{campo}/totalCount")) as u32,
        leidos: varios(s, &format!("/{campo}/items")).len() as u32,
        items: match que {
            "artistas" => r.artistas,
            "albumes" => r.albumes,
            _ => r.listas,
        },
    })
}

// ── Lo que suena ────────────────────────────────────────────────────────────

pub fn cancion(cual: &str) -> R<Option<Arc<Pista>>> {
    let uri = format!("spotify:track:{cual}");
    let d = gql("getTrack", json!({ "uri": uri }))?;
    Ok(pista(&d["trackUnion"], Extra { uri: &uri, ..NADA }))
}

/// Canciones parecidas a una, para seguir cuando se acaba la cola.
pub fn parecidas(cual: &str) -> R<Vec<Arc<Pista>>> {
    let d = gql("internalLinkRecommenderTrack", json!({ "uri": format!("spotify:track:{cual}"), "limit": 25, "offset": 0 }))?;
    Ok(varios(&d, "/seoRecommendedTrack/items").iter().filter_map(|i| pista(&i["data"], Extra { uri: i["_uri"].as_str().unwrap_or(""), ..NADA })).collect())
}

/// La lista que hace de radio de una canción, si Spotify la da.
pub fn radio(cual: &str) -> R<Option<String>> {
    let r = pedir(&format!("{SPCLIENT}inspiredby-mix/v2/seed_to_playlist/spotify:track:{cual}?response-format=json"), None)?;
    Ok(if r.estado == 200 { r.json()["mediaItems"][0]["uri"].as_str().map(id) } else { None })
}

#[derive(Clone, Debug, Default)]
pub struct Letra {
    pub al_ritmo: bool,
    pub lineas: Vec<(u32, String)>,
    pub fuente: String,
}

pub fn letra(cual: &str) -> R<Option<Letra>> {
    let r = pedir(&format!("{SPCLIENT}color-lyrics/v2/track/{cual}?format=json&vocalRemoval=false&market=from_token"), None)?;
    if r.estado != 200 {
        return Ok(None);
    }
    let v = r.json();
    let l = &v["lyrics"];
    let lineas: Vec<(u32, String)> = varios(l, "/lines").iter().map(|x| (num(x, "/startTimeMs") as u32, t(x, "/words"))).collect();
    if !lineas.iter().any(|x| !x.1.is_empty() && x.1 != "♪") {
        return Ok(None);
    }
    let fuente = t(l, "/providerDisplayName");
    Ok(Some(Letra { al_ritmo: l["syncType"] == "LINE_SYNCED", lineas, fuente: if fuente.is_empty() { "Spotify".into() } else { fuente } }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn quita_etiquetas_y_entidades() {
        assert_eq!(limpio("Lo <b>mejor</b> de Rosal&iacute;a &amp; m&aacute;s"), "Lo mejor de Rosal&iacute;a & m&aacute;s");
        assert_eq!(limpio("It&#x27;s &quot;fine&quot; &#39;ok&#39;"), "It's \"fine\" 'ok'");
        assert_eq!(limpio("a & b &"), "a & b &");
    }

    #[test]
    fn elige_fotos_por_tamano() {
        let f = foto(&json!([{ "url": "g", "width": 640 }, { "url": "c", "width": 64 }, { "url": "m", "width": 300 }]));
        assert_eq!((f.chica.as_str(), f.media.as_str(), f.grande.as_str()), ("c", "m", "g"));
        let f = foto(&json!([{ "url": "unica" }]));
        assert_eq!((f.chica.as_str(), f.grande.as_str()), ("unica", "unica"));
    }

    #[test]
    fn una_pista_se_guarda_y_se_recupera() {
        let p = Pista { id: "x".into(), nombre: "Ñ".into(), artistas: vec![Quien { id: "a".into(), nombre: "B".into() }], ms: 1234, sonable: true, ..Default::default() };
        assert_eq!(Pista::de_json(&p.a_json()).unwrap(), p);
    }
}

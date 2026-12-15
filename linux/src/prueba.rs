//! Comprobaciones de verdad contra Spotify y YouTube: `spotin --probar`. Solo en la versión de pruebas.
use crate::audio::Descarga;
use crate::{audio, letras, spotify as s, youtube};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

fn pista_buena(p: &s::Pista) -> Result<(), String> {
    if p.id.is_empty() || p.nombre.is_empty() {
        return Err("sin título".into());
    }
    if p.artistas.is_empty() {
        return Err("sin artista".into());
    }
    if p.ms == 0 {
        return Err("sin duración".into());
    }
    if p.foto.media.is_empty() {
        return Err("sin carátula".into());
    }
    Ok(())
}

pub fn todo() -> i32 {
    let mut fallos = 0;
    let mut paso = |nombre: &str, r: Result<String, String>, t: Instant| match r {
        Ok(d) => println!("bien {nombre} ({} ms) {d}", t.elapsed().as_millis()),
        Err(e) => {
            fallos += 1;
            println!("MAL  {nombre}: {e}");
        }
    };
    macro_rules! p {
        ($n:expr, $x:expr) => {{
            let t = Instant::now();
            #[allow(clippy::redundant_closure_call)]
            paso($n, (|| -> Result<String, String> { $x })(), t);
        }};
    }
    let e = |f: s::Fallo| f.texto;
    p!("sesión", crate::sesion::llaves(false).map(|l| format!("cuenta: {}", l.con_cuenta)));
    p!("inicio", {
        let x = s::inicio().map_err(e)?;
        if x.is_empty() { return Err("vacío".into()); }
        Ok(x.iter().map(|y| format!("{} {}", y.titulo, y.items.len())).collect::<Vec<_>>().join(" | "))
    });
    p!("sección", {
        let x = s::inicio().map_err(e)?;
        let y = x.iter().find(|y| !y.uri.is_empty()).ok_or("ninguna")?;
        let z = s::seccion_inicio(&y.uri).map_err(e)?;
        if z.items.is_empty() { return Err("vacía".into()); }
        Ok(format!("{} {}", z.titulo, z.items.len()))
    });
    p!("buscar", {
        let x = s::buscar("rosalia malamente").map_err(e)?;
        pista_buena(x.pistas.first().ok_or("sin canciones")?)?;
        if x.artistas.is_empty() || x.albumes.is_empty() || x.listas.is_empty() { return Err("faltan resultados".into()); }
        Ok(format!("{} — {}", x.pistas[0].nombre, x.pistas[0].quienes()))
    });
    for que in ["artistas", "albumes", "listas"] {
        p!("buscar por tipo", {
            let x = s::buscar_cosas(que, "rosalia", 0).map_err(e)?;
            if x.items.is_empty() { return Err(que.into()); }
            Ok(format!("{que} {}/{}", x.items.len(), x.total))
        });
    }
    p!("lista", {
        let x = s::lista("37i9dQZF1DXcBWIGoYBM5M", 0).map_err(e)?;
        pista_buena(x.pistas.first().ok_or("sin canciones")?)?;
        Ok(format!("{} {}/{} de {}", x.cosa.nombre, x.pistas.len(), x.total, x.cosa.dueno))
    });
    p!("álbum", {
        let x = s::album("355bjCHzRJztCzaG5Za4gq", 0).map_err(e)?;
        pista_buena(x.pistas.first().ok_or("sin canciones")?)?;
        Ok(format!("{} {} {} más {}", x.cosa.nombre, x.pistas.len(), x.fecha, x.mas.len()))
    });
    p!("artista", {
        let x = s::artista("7ltDVBr6mKbRvohxheJ9h1").map_err(e)?;
        pista_buena(x.populares.first().ok_or("sin populares")?)?;
        Ok(format!("{} {} álbumes {} parecidos {} cabecera {}", x.cosa.nombre, x.oyentes, x.albumes.len(), x.parecidos.len(), !x.cabecera.is_empty()))
    });
    p!("discografía", s::discografia("7ltDVBr6mKbRvohxheJ9h1", 0).map_err(e).map(|x| format!("{}/{}", x.items.len(), x.total)));
    p!("explorar", {
        let x = s::explorar().map_err(e)?;
        if x.len() < 5 { return Err("pocas".into()); }
        let c = s::categoria(&x[0].uri).map_err(e)?;
        Ok(format!("{} categorías; {} {}", x.len(), c.0, c.2.len()))
    });
    let canciones: Vec<_> = ["malamente rosalia", "bohemian rhapsody remastered", "hotel california live", "björk jóga", "yoasobi idol"]
        .iter()
        .filter_map(|t| s::buscar(t).ok().and_then(|r| r.pistas.first().cloned()))
        .collect();
    if let Some(c) = canciones.first() {
        p!("canción", s::cancion(&c.id).map_err(e).and_then(|x| x.ok_or("nada".into())).and_then(|x| pista_buena(&x).map(|_| x.nombre.clone())));
        p!("parecidas", s::parecidas(&c.id).map_err(e).and_then(|x| if x.is_empty() { Err("vacía".into()) } else { Ok(x.len().to_string()) }));
        p!("radio", s::radio(&c.id).map_err(e).map(|x| x.unwrap_or_else(|| "no".into())));
        p!("letra", letras::letra(c).map(|l| format!("{} líneas de {}, al ritmo {}", l.lineas.len(), l.fuente, l.al_ritmo)).ok_or("sin letra".into()));
    }
    for c in &canciones {
        p!("YouTube", youtube::audio(c, "alta").map(|a| format!("{} — {}: {} {} kbps {} KB {:+.1} dB", c.quienes(), c.nombre, a.video, a.kbps, a.bytes / 1024, a.alto)));
    }
    // Y que suene de verdad, si el ordenador tiene por dónde
    if let [a, b, ..] = &canciones[..] {
        let (tx, rx) = channel();
        audio::abrir(move |s| {
            let _ = tx.send(s);
        });
        audio::volumen(0.0);
        let espera = |ms: u64| rx.recv_timeout(Duration::from_millis(ms));
        p!("suena", {
            let x = youtube::audio(a, "alta")?;
            let y = youtube::audio(b, "alta")?;
            let t = Instant::now();
            audio::mandar(audio::Orden::Tocar { turno: 1, d: audio::Descarga::empezar(x.clone())?, alto: x.alto, desde: 0.0, pausada: false });
            match espera(20000) {
                Ok(audio::Suceso::Empieza(1)) => {}
                o => return Err(format!("{o:?}")),
            }
            let empieza = t.elapsed().as_millis();
            std::thread::sleep(Duration::from_millis(2500));
            let s1 = audio::sitio();
            audio::mandar(audio::Orden::Preparar { turno: 2, d: audio::Descarga::empezar(y.clone())?, alto: y.alto });
            audio::mandar(audio::Orden::Saltar(a.ms as f32 / 1000.0 - 6.0));
            std::thread::sleep(Duration::from_millis(1200));
            let s2 = audio::sitio();
            audio::mandar(audio::Orden::Pausar(true));
            std::thread::sleep(Duration::from_millis(400));
            let s3 = audio::sitio();
            std::thread::sleep(Duration::from_millis(900));
            let s4 = audio::sitio();
            audio::mandar(audio::Orden::Pausar(false));
            let fin = Instant::now();
            let mut vistos = vec![];
            while vistos.len() < 2 && fin.elapsed() < Duration::from_secs(20) {
                if let Ok(x) = espera(1000) {
                    vistos.push(format!("{x:?}"));
                }
            }
            std::thread::sleep(Duration::from_millis(1500));
            let s5 = audio::sitio();
            let r = format!("empieza a los {empieza} ms, a 2,5 s va por {s1:.1}; tras saltar {s2:.1}; en pausa {s3:.1}={s4:.1}; luego {vistos:?}; la segunda por {s5:.1}");
            if s1 < 1.5 || s2 < a.ms as f32 / 1000.0 - 7.0 || (s3 - s4).abs() > 0.15 || vistos.len() < 2 || s5 < 0.5 { return Err(r); }
            Ok(r)
        });
    }
    println!("{}", if fallos > 0 { format!("\n{fallos} mal") } else { "\nTodo bien".into() });
    i32::from(fallos > 0)
}

/// Toca un archivo: para saber que la salida de sonido funciona sin depender de YouTube.
pub fn sonido(ruta: &str) -> i32 {
    let (tx, rx) = channel();
    audio::abrir(move |s| {
        let _ = tx.send(s);
    });
    audio::volumen(0.3);
    let d = match Descarga::de_archivo(ruta) {
        Ok(d) => d,
        Err(e) => {
            println!("MAL  {e}");
            return 1;
        }
    };
    audio::mandar(audio::Orden::Tocar { turno: 1, d, alto: 0.0, desde: 0.0, pausada: false });
    let r = rx.recv_timeout(Duration::from_secs(10));
    // Se mira cuánto avanza, no cuánto tarda en arrancar: el altavoz de mentira es perezoso
    std::thread::sleep(Duration::from_millis(3000));
    let s1 = audio::sitio();
    std::thread::sleep(Duration::from_millis(3000));
    let s2 = audio::sitio();
    audio::mandar(audio::Orden::Saltar(12.0));
    std::thread::sleep(Duration::from_millis(1500));
    let s3 = audio::sitio();
    audio::mandar(audio::Orden::Pausar(true));
    std::thread::sleep(Duration::from_millis(600));
    let s4 = audio::sitio();
    std::thread::sleep(Duration::from_millis(1200));
    let s5 = audio::sitio();
    {
        use rodio::cpal::traits::HostTrait;
        println!("     sale por {:?}", rodio::cpal::default_host().id());
        let _ = rodio::cpal::default_host().default_output_device().is_some();
    }
    let bien = matches!(r, Ok(audio::Suceso::Empieza(1))) && s1 > 1.5 && (s2 - s1 - 3.0).abs() < 0.8 && s3 > 12.2 && (s5 - s4).abs() < 0.2;
    println!("{} sonido: {r:?}, a los 3 s va por {s1:.1}, a los 6 por {s2:.1}, tras saltar a 12 por {s3:.1}, en pausa {s4:.1}={s5:.1}", if bien { "bien" } else { "MAL " });
    i32::from(!bien)
}

// ── Manejar la ventana desde un guion ───────────────────────────────────────

/// Los pasos de SPOTIN_GUION, uno por línea: ir, clic, foto, hasta… Para ver que todo responde.
pub fn guion() {
    use crate::app::{app, Ruta};
    use crate::spotify::Cosa;
    use slint::platform::{PointerEventButton as B, WindowEvent as W};
    use slint::{ComponentHandle, Global, LogicalPosition};
    use std::cell::RefCell;

    let Some(ruta) = std::env::var_os("SPOTIN_GUION") else { return };
    let lineas: Vec<String> = std::fs::read_to_string(ruta).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    thread_local!(static RELOJ: slint::Timer = slint::Timer::default());
    struct Va {
        n: usize,
        hasta: Instant,
        espera: Option<(String, Instant)>,
        fallos: u32,
    }
    let va = RefCell::new(Va { n: 0, hasta: Instant::now(), espera: None, fallos: 0 });
    let estado = || {
        app().e(|e| {
            format!(
                "vista {:?} cargando {} fallo «{}» filas {}/{} estantes {} | {} — {} {}/{} sonando {} esperando {} | panel {} menú {} aviso «{}»",
                e.get_vista(), e.get_cargando(), e.get_fallo(), slint::Model::row_count(&e.get_filas()), e.get_filas_total(), slint::Model::row_count(&e.get_estantes()),
                e.get_titulo(), e.get_artistas(), e.get_tiempo(), e.get_total(), e.get_sonando(), e.get_esperando(), e.get_panel(), e.get_menu(), e.get_aviso()
            )
        })
    };
    let cumple = move |q: &str| -> bool {
        let a = app();
        let s = a.e(|e| (e.get_cargando(), e.get_esperando(), e.get_sonando(), e.get_letra_estado(), e.get_bib_estado()));
        match q {
            "cargado" => !s.0,
            "suena" => s.2 && !s.1 && a.donde() > 0.8,
            "letra" => s.3 >= 2,
            "biblioteca" => s.4 == 2,
            _ => true,
        }
    };
    RELOJ.with(|r| {
        r.start(slint::TimerMode::Repeated, Duration::from_millis(25), move || {
            let mut v = va.borrow_mut();
            if Instant::now() < v.hasta {
                return;
            }
            if let Some((q, tope)) = v.espera.clone() {
                if cumple(&q) {
                    v.espera = None;
                } else if Instant::now() > tope {
                    println!("MAL  no llega «{q}»: {}", estado());
                    v.fallos += 1;
                    v.espera = None;
                } else {
                    return;
                }
            }
            let Some(l) = lineas.get(v.n).cloned() else {
                println!("{}", if v.fallos > 0 { format!("{} pasos mal", v.fallos) } else { "Guion bien".into() });
                std::process::exit(i32::from(v.fallos > 0));
            };
            v.n += 1;
            let (que, resto) = l.split_once(' ').unwrap_or((&l, ""));
            let n: Vec<f32> = resto.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            let a = app();
            let w = a.ventana();
            let manda = |e: W| {
                let _ = w.window().dispatch_event_with_result(e);
            };
            let en = |n: &[f32]| LogicalPosition::new(n[0], n[1]);
            match que {
                "espera" => v.hasta = Instant::now() + Duration::from_millis(n[0] as u64),
                "hasta" => v.espera = Some((resto.split_whitespace().next().unwrap_or("").into(), Instant::now() + Duration::from_millis(n.first().copied().unwrap_or(20000.0) as u64))),
                "ir" => {
                    let (c, id) = resto.split_once(' ').unwrap_or((resto, ""));
                    let id = id.to_string();
                    a.ir(match c {
                        "explorar" => Ruta::Explorar,
                        "lista" => Ruta::Lista(id),
                        "album" => Ruta::Album(id),
                        "artista" => Ruta::Artista(id),
                        "letra" => Ruta::Letra,
                        "ajustes" => Ruta::Ajustes,
                        _ => Ruta::Inicio,
                    });
                }
                "buscar" => {
                    a.e(|e| e.set_busqueda(resto.into()));
                    a.buscar(resto);
                }
                "filtro" => crate::A::get(&w).invoke_filtro(n[0] as i32),
                "atras" => a.atras(),
                "adelante" => a.adelante(),
                "mover" => manda(W::PointerMoved { position: en(&n) }),
                "clic" | "doble" | "derecho" => {
                    manda(W::PointerMoved { position: en(&n) });
                    let b = if que == "derecho" { B::Right } else { B::Left };
                    for _ in 0..if que == "doble" { 2 } else { 1 } {
                        manda(W::PointerPressed { position: en(&n), button: b });
                        manda(W::PointerReleased { position: en(&n), button: b });
                    }
                }
                "rueda" => manda(W::PointerScrolled { position: en(&n), delta_x: 0.0, delta_y: n[2] }),
                "tecla" => {
                    use slint::platform::Key;
                    let t: slint::SharedString = match resto {
                        "esc" => Key::Escape.into(),
                        "espacio" => " ".into(),
                        "abajo" => Key::DownArrow.into(),
                        x => x.into(),
                    };
                    manda(W::KeyPressed { text: t.clone() });
                    manda(W::KeyReleased { text: t });
                }
                "alto" => a.e(|e| e.set_alto_centro(-n[0])),
                "tocar" => crate::A::get(&w).invoke_cab_tocar(),
                "fila" => crate::A::get(&w).invoke_fila_tocar(n[0] as i32),
                "opcion" => crate::A::get(&w).invoke_opcion(n[0] as i32),
                "panel" => a.ver_panel(n[0] as i32),
                "saltar" => a.saltar(if n[0] < 0.0 { a.dura() + n[0] } else { n[0] }),
                "siguiente" => a.siguiente(),
                "completa" => a.completa(n[0] > 0.0),
                "tam" => w.window().set_size(slint::LogicalSize::new(n[0], n[1])),
                "cuenta-falsa" => {
                    a.cuenta_es(Some(s::Yo { nombre: "Cuenta de prueba".into(), foto: String::new() }), false);
                    crate::red::lanzar(
                        || {
                            let mut l: Vec<Cosa> = vec![];
                            for (q, t, n) in [("listas", "éxitos españa", 3), ("albumes", "estopa", 2), ("artistas", "pop español", 2), ("listas", "rock español", 4), ("listas", "chill", 5), ("albumes", "fito", 4)] {
                                l.extend(s::buscar_cosas(q, t, 0).map(|p| p.items).unwrap_or_default().into_iter().take(n));
                            }
                            l
                        },
                        |l| app().biblioteca_llega(Ok(l)),
                    );
                }
                "foto" => match w.window().take_snapshot() {
                    Ok(b) => {
                        let _ = image::RgbaImage::from_raw(b.width(), b.height(), b.as_bytes().to_vec()).map(|i| image::DynamicImage::ImageRgba8(i).to_rgb8().save(resto));
                    }
                    Err(x) => println!("sin foto: {x}"),
                },
                "estado" => println!("{}", estado()),
                "ram" => println!("RAM {resto}: {}", ram()),
                otro => println!("no conozco «{otro}»"),
            }
        })
    });
}

/// Lo que ocupa Spotin: en Linux, la parte propia más la que le toca de lo compartido (PSS).
fn ram() -> String {
    let t = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let de = |k: &str| t.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0;
    if t.is_empty() {
        return "no se puede medir aquí".into();
    }
    format!("PSS {:.1} MB, RSS {:.1} MB, propia {:.1} MB", de("Pss:"), de("Rss:"), de("Private_Dirty:") + de("Private_Clean:"))
}

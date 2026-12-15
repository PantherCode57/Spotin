// Spotin para Linux.
#![cfg_attr(all(not(feature = "prueba"), not(debug_assertions)), windows_subsystem = "windows")]

mod ajustes;
mod app;
mod audio;
mod cola;
mod imagenes;
mod letras;
mod mpris;
mod parecido;
#[cfg(feature = "prueba")]
mod prueba;
mod red;
mod sesion;
mod sonar;
mod spotify;
mod texto;
mod youtube;

slint::include_modules!();

use slint::{ComponentHandle, Global};
use std::time::Duration;

/// Pone un texto en el portapapeles. Slint lo hace por el campo de texto que ya tiene.
pub fn copiar(v: &Ventana, texto: &str) -> bool {
    v.invoke_copiar(texto.into());
    true
}

#[cfg(target_os = "linux")]
fn soy_el_unico() -> bool {
    use std::os::fd::AsRawFd;
    let _ = std::fs::create_dir_all(ajustes::cache());
    let Ok(f) = std::fs::OpenOptions::new().create(true).write(true).truncate(false).open(ajustes::cache().join("abierto")) else { return true };
    let unico = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0;
    // El candado dura lo que el programa
    std::mem::forget(f);
    unico
}
#[cfg(not(target_os = "linux"))]
fn soy_el_unico() -> bool {
    true
}

fn main() {
    red::ahorrar_memoria();
    #[cfg(feature = "prueba")]
    if std::env::args().any(|a| a == "--probar") {
        std::process::exit(prueba::todo());
    }
    #[cfg(feature = "prueba")]
    if let Some(f) = std::env::args().skip_while(|a| a != "--probar-sonido").nth(1) {
        std::process::exit(prueba::sonido(&f));
    }
    if std::env::args().any(|a| a == "--version") {
        println!("spotin {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if !soy_el_unico() {
        // Ya hay uno abierto: que se enseñe ese
        let _ = std::process::Command::new("dbus-send")
            .args(["--session", "--dest=org.mpris.MediaPlayer2.spotin", "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Raise"])
            .status();
        return;
    }
    audio::limpiar();
    std::thread::spawn(imagenes::limpiar_disco);

    let v = match Ventana::new() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Spotin no puede abrir su ventana: {e}");
            std::process::exit(1);
        }
    };
    #[cfg(target_os = "linux")]
    let _ = slint::set_xdg_app_id("spotin");
    v.set_ancho_guardado((ajustes::numero("ancho") as f32).clamp(780.0, 3840.0));
    v.set_alto_guardado((ajustes::numero("alto") as f32).clamp(540.0, 2160.0));
    audio::abrir(|s| {
        let _ = slint::invoke_from_event_loop(move || app::app().suceso(s));
    });
    mpris::abrir();
    let a = app::App::crear(&v);
    E::get(&v).set_intro(ajustes::si("intro"));
    v.on_cambia_tamano(|| {
        let a = app::app();
        let w = a.ventana();
        let w = w.window();
        imagenes::poner_escala(w.scale_factor());
        if !w.is_maximized() && !w.is_fullscreen() {
            let t = w.size().to_logical(w.scale_factor());
            ajustes::poner("ancho", t.width as f64);
            ajustes::poner("alto", t.height as f64);
        }
    });
    v.window().on_close_requested(|| {
        app::app().apuntar();
        ajustes::guardar();
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });
    if let Err(e) = v.show() {
        eprintln!("Spotin no puede abrir su ventana: {e}");
        std::process::exit(1);
    }
    imagenes::poner_escala(v.window().scale_factor());
    v.invoke_enfocar();
    a.recuperar();
    a.ir(app::Ruta::Inicio);
    a.mirar_cuenta(false);
    slint::Timer::single_shot(Duration::from_secs(9), || app::app().e(|e| e.set_intro(false)));
    // Un rato después de arrancar, se devuelve lo que sobró
    slint::Timer::single_shot(Duration::from_secs(12), red::soltar_memoria);
    #[cfg(feature = "prueba")]
    prueba::guion();
    let _ = slint::run_event_loop();
    audio::limpiar();
}

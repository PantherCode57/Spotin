//! Los mandos multimedia del escritorio: las teclas del teclado y el menú de sonido de COSMIC.
use crate::cola::Cola;
#[cfg(target_os = "linux")]
use crate::cola::Repetir;
use crate::spotify::Pista;

#[cfg(not(target_os = "linux"))]
mod dentro {
    use super::*;
    pub fn abrir() {}
    pub fn pista(_: &Pista) {}
    pub fn estado(_: bool, _: bool, _: &Cola) {}
    pub fn sitio(_: f32) {}
    pub fn saltado(_: f32) {}
}

#[cfg(target_os = "linux")]
mod dentro {
    use super::*;
    use crate::ajustes;
    use crate::app::app;
    use slint::{ComponentHandle as _, Global as _};
    use mpris_server::{LoopStatus, Metadata, PlaybackStatus, Player, Time, TrackId};
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::OnceLock;
    use std::time::Duration;

    enum Cambio {
        Pista { titulo: String, artistas: Vec<String>, album: String, foto: String, id: String, ms: u32 },
        Estado { sonando: bool, hay: bool, aleatorio: bool, repetir: LoopStatus },
        Saltado(f32),
    }

    static MANDA: OnceLock<Sender<Cambio>> = OnceLock::new();
    static SITIO: AtomicU64 = AtomicU64::new(0);

    fn mandar(x: Cambio) {
        if let Some(m) = MANDA.get() {
            let _ = m.send(x);
        }
    }

    pub fn pista(p: &Pista) {
        mandar(Cambio::Pista {
            titulo: p.nombre.clone(),
            artistas: p.artistas.iter().map(|a| a.nombre.clone()).collect(),
            album: p.album.nombre.clone(),
            foto: p.foto.media.clone(),
            id: p.id.clone(),
            ms: p.ms,
        });
    }
    pub fn estado(sonando: bool, hay: bool, c: &Cola) {
        mandar(Cambio::Estado {
            sonando,
            hay,
            aleatorio: c.aleatorio,
            repetir: match c.repetir {
                Repetir::No => LoopStatus::None,
                Repetir::Todo => LoopStatus::Playlist,
                Repetir::Una => LoopStatus::Track,
            },
        });
    }
    pub fn sitio(s: f32) {
        SITIO.store((s.max(0.0) * 1_000_000.0) as u64, Relaxed);
    }
    pub fn saltado(s: f32) {
        sitio(s);
        mandar(Cambio::Saltado(s));
    }

    fn hacer(f: impl FnOnce() + Send + 'static) {
        let _ = slint::invoke_from_event_loop(f);
    }

    pub fn abrir() {
        let (tx, rx) = channel();
        let _ = MANDA.set(tx);
        let _ = std::thread::Builder::new().name("mpris".into()).stack_size(1024 * 1024).spawn(move || {
            // Sin bus de sesión no hay mandos, y no pasa nada
            let _ = async_io::block_on(servir(rx));
        });
    }

    async fn servir(rx: Receiver<Cambio>) -> mpris_server::zbus::Result<()> {
        let p = Player::builder("spotin")
            .identity("Spotin")
            .desktop_entry("spotin")
            .can_play(true)
            .can_pause(true)
            .can_go_next(true)
            .can_go_previous(true)
            .can_seek(true)
            .can_control(true)
            .can_raise(true)
            .can_quit(true)
            .volume(ajustes::numero("volumen"))
            .build()
            .await?;
        p.connect_play_pause(|_| hacer(|| app().alternar()));
        p.connect_play(|_| {
            hacer(|| {
                if !app().sonando() {
                    app().alternar()
                }
            })
        });
        p.connect_pause(|_| {
            hacer(|| {
                if app().sonando() {
                    app().alternar()
                }
            })
        });
        p.connect_stop(|_| {
            hacer(|| {
                if app().sonando() {
                    app().alternar()
                }
            })
        });
        p.connect_next(|_| hacer(|| app().siguiente()));
        p.connect_previous(|_| hacer(|| app().anterior()));
        p.connect_seek(|_, d| {
            let s = d.as_micros() as f32 / 1e6;
            hacer(move || app().saltar((app().donde() + s).max(0.0)))
        });
        p.connect_set_position(|_, _, d| {
            let s = d.as_micros() as f32 / 1e6;
            hacer(move || app().saltar(s))
        });
        p.connect_set_volume(|_, v| hacer(move || app().volumen(v as f32)));
        p.connect_set_shuffle(|_, si| {
            hacer(move || {
                if app().cola.borrow().aleatorio != si {
                    app().aleatorio()
                }
            })
        });
        p.connect_set_loop_status(|_, l| {
            hacer(move || {
                let quiero = match l {
                    LoopStatus::None => Repetir::No,
                    LoopStatus::Playlist => Repetir::Todo,
                    LoopStatus::Track => Repetir::Una,
                };
                for _ in 0..3 {
                    if app().cola.borrow().repetir == quiero {
                        break;
                    }
                    app().repetir();
                }
            })
        });
        p.connect_raise(|_| hacer(|| app().ventana().window().set_minimized(false)));
        p.connect_quit(|_| hacer(|| crate::A::get(&app().ventana()).invoke_cerrar()));

        let corre = p.run();
        let mira = async {
            loop {
                while let Ok(x) = rx.try_recv() {
                    let _ = aplicar(&p, x).await;
                }
                p.set_position(Time::from_micros(SITIO.load(Relaxed) as i64));
                async_io::Timer::after(Duration::from_millis(250)).await;
            }
        };
        futures_o(corre, mira).await;
        Ok(())
    }

    /// Las dos cosas a la vez; ninguna acaba.
    async fn futures_o<A: std::future::Future, B: std::future::Future>(a: A, b: B) {
        let mut a = std::pin::pin!(a);
        let mut b = std::pin::pin!(b);
        std::future::poll_fn(|cx| {
            let _ = a.as_mut().poll(cx);
            let _ = b.as_mut().poll(cx);
            std::task::Poll::<()>::Pending
        })
        .await
    }

    async fn aplicar(p: &Player, x: Cambio) -> mpris_server::zbus::Result<()> {
        match x {
            Cambio::Pista { titulo, artistas, album, foto, id, ms } => {
                let mut m = Metadata::builder().title(titulo).artist(artistas).album(album).length(Time::from_millis(ms as i64));
                if !foto.is_empty() {
                    m = m.art_url(foto);
                }
                if let Ok(t) = TrackId::try_from(format!("/spotin/pista/{id}")) {
                    m = m.trackid(t);
                }
                p.set_metadata(m.build()).await
            }
            Cambio::Estado { sonando, hay, aleatorio, repetir } => {
                p.set_playback_status(if sonando { PlaybackStatus::Playing } else if hay { PlaybackStatus::Paused } else { PlaybackStatus::Stopped }).await?;
                p.set_shuffle(aleatorio).await?;
                p.set_loop_status(repetir).await
            }
            Cambio::Saltado(s) => p.seeked(Time::from_micros((s * 1e6) as i64)).await,
        }
    }
}

pub use dentro::*;

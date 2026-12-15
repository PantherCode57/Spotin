# Spotin para PC (Linux)

La versión de escritorio de Spotin: nativa, en Rust, con la interfaz en [Slint](https://slint.dev) dibujada
por el procesador. No lleva navegador dentro.

- **Biblioteca, búsqueda y letras:** de Spotify, con las mismas consultas que hace su web.
- **Sonido:** de YouTube Music (AAC a unos 130 kbps), una canción cada vez y en un archivo temporal.
- **Entrar:** `spotin-cuenta` abre la página de Spotify con WebKitGTK y se cierra. La contraseña solo la ve
  esa página. Cada 50 minutos se vuelve a abrir unos segundos, sin verse, para renovar el permiso.

## Instalar

Descarga el paquete de [Releases → linux](../../../releases/tag/linux). La guía está en
[docs/instalar-linux.md](../docs/instalar-linux.md).

## Compilar

```sh
sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev libxkbcommon-dev libwayland-dev
cargo build --release
python3 empaquetar/empaquetar.py target/release/spotin
```

Al subir cambios de esta carpeta a `main`, GitHub lo compila y lo prueba en Ubuntu y dentro de PorteuX
(`.github/workflows/linux.yml`). Si todo va bien, los paquetes se publican en *Releases → linux*.

## Cómo está hecho

| Archivo | Qué hace |
| --- | --- |
| `ui/*.slint` | La interfaz |
| `src/app.rs` | Las pantallas, la biblioteca y los menús |
| `src/sonar.rs`, `src/cola.rs` | Lo que suena y lo que viene después |
| `src/audio.rs` | Descarga y toca |
| `src/youtube.rs`, `src/parecido.rs` | Encuentra cada canción y su audio |
| `src/spotify.rs`, `src/sesion.rs` | Lo que se le pide a Spotify |
| `src/imagenes.rs` | Las carátulas, al tamaño justo |
| `src/mpris.rs` | Las teclas multimedia y el menú de sonido |
| `cuenta/spotin-cuenta` | La puerta de Spotify |

Datos: `~/.config/Spotin` (ajustes), `~/.cache/Spotin` (fotos y lo que suena) y `~/.local/share/Spotin` (la
sesión de Spotify).

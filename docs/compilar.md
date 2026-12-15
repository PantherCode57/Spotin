# Compilar Spotin

No hace falta compilar para usar Spotin: cada versión ya está en [Releases](../../../releases). Esto es
para quien quiera cambiar el código.

## Android

**Necesitas:** JDK 21 y el Android SDK (con Android Studio ya vienen los dos).

```sh
cd android
./gradlew :app:assembleRelease
```

El APK queda en `android/app/build/outputs/apk/release/`.

- Se firma con `android/app/debug.keystore`, que está en el repo a propósito: así cualquier APK compilado
  desde aquí se instala encima del anterior.
- Si quieres tu propia clave, crea `android/app/spotin-signing.properties` (`storeFile`, `storePassword`,
  `keyAlias`, `keyPassword`). Está en `.gitignore`, así que nunca se sube.
- Para abrirlo en Android Studio: *Open* → la carpeta `android`.

### Partes de la app

| Carpeta (`android/app/src/main/java/com/music/spotui/`) | Qué hay |
| --- | --- |
| `ui/screens` | Las pantallas |
| `ui/kit` | Las piezas comunes de la interfaz (cabeceras, grupos, interruptores…) |
| `di/SongPlayer.kt` | El reproductor |
| `ui/notification/PlaybackService.kt` | La notificación y Android Auto |
| `alarm/` | El despertador, el modo mesa y el widget de reloj |
| `audio/` | Ecualizador y su widget |
| `data/Gustos.kt` | El algoritmo *Para ti* |
| `providers/` | De dónde sale el audio (YouTube, Tidal, Qobuz) |

## Linux

**Necesitas:** Rust y estas librerías (en Ubuntu/Debian):

```sh
sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev libxkbcommon-dev libwayland-dev
cd linux
cargo build --release
python3 empaquetar/empaquetar.py target/release/spotin   # crea los paquetes en dist/
```

Más detalle en [linux/README.md](../linux/README.md).

## Compilación automática

Los archivos de `.github/workflows/` hacen todo esto solos en GitHub cada vez que se sube algo a `main`:

- **android.yml**: compila el APK, lo abre en un emulador de Android 14 y, si arranca bien, lo publica
  en *Releases → android*.
- **linux.yml**: pasa las pruebas, crea los paquetes, los prueba en Ubuntu y en PorteuX, y los publica
  en *Releases → linux*.

<p align="center">
  <img src="docs/imagenes/banner.png" alt="Spotin: tu música en Android, Android Auto y Linux" width="100%">
</p>

<p align="center">
  <a href="../../releases/tag/android"><img alt="Descargar para Android" src="https://img.shields.io/badge/Android-descargar%20APK-1ED760?style=for-the-badge&logo=android&logoColor=white&labelColor=0E1015"></a>
  <a href="../../releases/tag/linux"><img alt="Descargar para Linux" src="https://img.shields.io/badge/Linux-descargar-1ED760?style=for-the-badge&logo=linux&logoColor=white&labelColor=0E1015"></a>
  <img alt="Licencia GPL-3.0" src="https://img.shields.io/badge/licencia-GPL--3.0-B6BCC8?style=for-the-badge&labelColor=0E1015">
</p>

**Spotin** es un reproductor de música ligero y rápido para **Android**, **Android Auto** y **Linux**.
Busca y reproduce cualquier canción, la descarga en calidad sin pérdida, te despierta por las mañanas con la
música que tú elijas y aprende lo que te gusta escuchar, sin servidores propios ni anuncios.

---

## Índice

- [Qué tiene](#qué-tiene)
- [Pantallas](#pantallas)
- [Instalar](#instalar)
- [Cómo está organizado el repo](#cómo-está-organizado-el-repo)
- [Compilar desde el código](#compilar-desde-el-código)
- [Créditos y licencia](#créditos-y-licencia)

---

## Qué tiene

<table>
<tr>
<td width="50%" valign="top">

### 📱 Android

- **Cualquier canción**: suena desde YouTube Music.
- **Descargas sin pérdida (FLAC)** desde Tidal y Qobuz, guardadas **con su carátula**.
- **Para ti**: un algoritmo propio que aprende en tu móvil qué escuchas, a qué hora y qué saltas.
  Te prepara filas como *Para esta noche*, *Lo que más escuchas* o *Vuelve a escuchar*.
- **Letras** sincronizadas y **vídeo de fondo** cuando la canción tiene videoclip.
- **Despertador** con varias alarmas: cada una con su canción, lista o carpeta, subida de volumen
  gradual y **modo mesa** (reloj grande para la mesilla).
- **Temporizador** para dormir, **ecualizador** de 5 bandas con graves y sonido envolvente.
- **Widgets**: tus listas (tócalas y suenan sin abrir la app), reloj y ecualizador.
- **Ajustes** por apartados desplegables: colores, esquinas, letra, calidad, fundido entre canciones,
  copia de seguridad…
- Va fina en móviles viejos y en tablets: el APK pesa **unos 7 MB**.

</td>
<td width="50%" valign="top">

<img src="docs/imagenes/android.png" alt="Spotin en Android" width="100%">

</td>
</tr>
<tr>
<td width="50%" valign="top">

<img src="docs/imagenes/android-auto.png" alt="Spotin en Android Auto" width="100%">

</td>
<td width="50%" valign="top">

### 🚗 Android Auto

Tres secciones pensadas para mirar poco y tocar menos:

- **Para ti**: tus últimas listas y tus mezclas.
- **Biblioteca**: favoritas, descargas, álbumes y tus listas.
- **Mi carpeta**: la música que tienes en el móvil.

La búsqueda (también por voz) y la barra de lo que suena siempre a mano.
Más en [docs/android-auto.md](docs/android-auto.md).

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 🐧 Linux

- Programa **nativo en Rust** con interfaz [Slint](https://slint.dev): sin navegador dentro,
  arranca al momento.
- Teclas multimedia y menú de sonido del escritorio (MPRIS).
- Paquetes para **Ubuntu, Debian, Mint y Pop!_OS**, uno genérico y un módulo para **PorteuX**
  (USB arrancable).

</td>
<td width="50%" valign="top">

<img src="docs/imagenes/linux.png" alt="Spotin en Linux" width="100%">

</td>
</tr>
</table>

## Pantallas

<p align="center">
  <img src="docs/imagenes/pantallas/inicio.png" width="19%" alt="Inicio">
  <img src="docs/imagenes/pantallas/reproductor.png" width="19%" alt="Reproductor">
  <img src="docs/imagenes/pantallas/biblioteca.png" width="19%" alt="Biblioteca">
  <img src="docs/imagenes/pantallas/despertador.png" width="19%" alt="Despertador">
  <img src="docs/imagenes/pantallas/ajustes.png" width="19%" alt="Ajustes">
</p>
<p align="center">
  <img src="docs/imagenes/pantallas/buscar.png" width="19%" alt="Buscar">
  <img src="docs/imagenes/pantallas/ecualizador.png" width="19%" alt="Ecualizador">
  <img src="docs/imagenes/pantallas/noche.png" width="58%" alt="Modo mesa">
</p>
<p align="center">
  <img src="docs/imagenes/pantallas/coche.png" width="80%" alt="Spotin en Android Auto">
</p>

## Instalar

| Dónde | Qué descargar | Guía |
| --- | --- | --- |
| **Android 8 o más nuevo** (móvil o tablet) | `Spotin.apk` de [Releases → Android](../../releases/tag/android) | [docs/instalar-android.md](docs/instalar-android.md) |
| **Ubuntu, Debian, Mint, Pop!_OS** | `spotin_*_amd64.deb` de [Releases → Linux](../../releases/tag/linux) | [docs/instalar-linux.md](docs/instalar-linux.md) |
| **Otras distribuciones Linux** | `spotin-*-linux-x86_64.tar.gz` | [docs/instalar-linux.md](docs/instalar-linux.md) |
| **PorteuX** | `14-spotin.xzm` | [docs/instalar-linux.md](docs/instalar-linux.md#porteux) |

En Android, las versiones nuevas se instalan encima de la anterior sin perder nada.

## Cómo está organizado el repo

```
spotin/
├── android/          App de Android y Android Auto (Kotlin + Jetpack Compose)
│   ├── app/          La app: pantallas, reproductor, despertador, widgets, Android Auto
│   ├── innertube/    Cliente de YouTube Music
│   ├── spotify/      Cliente de la biblioteca de Spotify
│   └── androidx/     Piezas de AndroidX adaptadas
├── linux/            Versión de escritorio para Linux (Rust + Slint)
│   ├── src/          Código
│   ├── ui/           Interfaz, iconos y fuentes
│   ├── cuenta/       Ventana para iniciar sesión
│   ├── empaquetar/   Genera el .deb, el .tar.gz y el módulo de PorteuX
│   └── pruebas/      Pruebas automáticas con escritorio simulado
├── docs/             Guías e imágenes
└── .github/          Compilación y pruebas automáticas (GitHub Actions)
```

Cada vez que se sube un cambio a `main`, GitHub compila la versión que toque. La app de Android se
**abre en un emulador** antes de publicarse, así que una versión que se cierra al arrancar nunca llega a
Releases. La de Linux se prueba en Ubuntu y dentro de PorteuX.

## Compilar desde el código

Está todo en [docs/compilar.md](docs/compilar.md). En resumen:

```sh
# Android (JDK 21 y Android SDK)
cd android && ./gradlew :app:assembleRelease

# Linux (Rust)
cd linux && cargo build --release
```

## Créditos y licencia

Spotin nació a partir de [Spotui](https://github.com/H4zh4n/Spotui), de H4zh4n, y de los proyectos en los
que este se apoya. Desde entonces se ha rehecho casi entero. La lista completa está en
[CREDITOS.md](CREDITOS.md).

Es software libre bajo la licencia **[GPL-3.0](LICENSE)**: puedes usarlo, estudiarlo, cambiarlo y
compartirlo, siempre con esta misma licencia.

> Spotin es un proyecto personal y educativo. No tiene relación con Spotify, YouTube, Google, Tidal ni
> Qobuz. Sus nombres y marcas son de sus dueños. Úsalo respetando las condiciones de cada servicio.

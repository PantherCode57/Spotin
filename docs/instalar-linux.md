# Instalar Spotin en Linux

Los paquetes están en [Releases → Spotin para Linux](../../../releases/tag/linux). Son para ordenadores
**x86_64** (64 bits, Intel o AMD).

## Ubuntu, Debian, Linux Mint y Pop!_OS

Descarga `spotin_*_amd64.deb` y, en una terminal, en la carpeta donde lo hayas descargado:

```sh
sudo apt install ./spotin_*_amd64.deb
```

Aparecerá **Spotin** en el menú de aplicaciones. Para quitarlo: `sudo apt remove spotin`.

## Otras distribuciones

Descarga `spotin-*-linux-x86_64.tar.gz` y:

```sh
tar xzf spotin-*-linux-x86_64.tar.gz
cd spotin-*/
./instalar.sh
```

Para iniciar sesión, Spotin necesita **WebKitGTK 4.1** (en casi todas las distribuciones se llama
`webkit2gtk-4.1` o `libwebkit2gtk-4.1-0`).

## PorteuX

1. Copia `14-spotin.xzm` a la carpeta `porteux/modules/` de tu USB.
2. Reinicia.

El módulo ya trae WebKitGTK dentro, porque PorteuX no lo incluye.

## Iniciar sesión

Al entrar por primera vez, Spotin abre una ventana con la página de inicio de sesión. La contraseña la
escribes tú en esa página y Spotin no la guarda. Cuando terminas, la ventana se cierra sola.

## Dónde guarda las cosas

| Carpeta | Qué hay |
| --- | --- |
| `~/.config/Spotin` | Ajustes |
| `~/.cache/Spotin` | Carátulas y lo que está sonando (se puede borrar) |
| `~/.local/share/Spotin` | La sesión iniciada |

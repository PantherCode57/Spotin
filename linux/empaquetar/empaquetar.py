"""Hace los paquetes de Spotin para Linux con el programa ya compilado.

    python3 empaquetar/empaquetar.py target/release/spotin

Deja en dist/ el .deb (Pop!_OS, Ubuntu, Debian, Mint) y el .tar.gz con su instalador (los demás).
"""
import gzip
import hashlib
import io
import lzma
import re
import sys
import tarfile
import time
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
DIST = RAIZ / 'dist'
VERSION = re.search(r'^version = "(.+)"', (RAIZ / 'Cargo.toml').read_text(encoding='utf-8'), re.M).group(1)
FECHA = int(time.time())

ESCRITORIO = '''[Desktop Entry]
Type=Application
Name=Spotin
GenericName=Reproductor de música
Comment=Escucha música
Exec=spotin
Icon=spotin
Terminal=false
Categories=AudioVideo;Audio;Music;Player;
Keywords=música;canciones;listas;spotify;
StartupWMClass=spotin
StartupNotify=true
'''

CONTROL = '''Package: spotin
Version: {version}
Section: sound
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.34), libasound2t64 | libasound2, libfontconfig1, libxkbcommon0, libwayland-client0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, python3, python3-gi, gir1.2-gtk-3.0, gir1.2-webkit2-4.1
Recommends: pipewire-alsa | libasound2-plugins
Installed-Size: {tamano}
Maintainer: Spotin <spotin@localhost>
Description: Spotin, reproductor de música
 Tu biblioteca de Spotify con el sonido de YouTube Music. Nativo y ligero.
'''

TRAS = '''#!/bin/sh
set -e
update-desktop-database -q /usr/share/applications 2>/dev/null || true
gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor 2>/dev/null || true
exit 0
'''

INSTALAR = '''#!/bin/sh
# Instala Spotin en un Linux que no usa .deb (Arch, Fedora, openSUSE…).
set -e
aqui=$(cd "$(dirname "$0")" && pwd)
if [ "$(id -u)" -ne 0 ]; then exec sudo "$0" "$@"; fi
cp -r "$aqui/usr" /
update-desktop-database -q /usr/share/applications 2>/dev/null || true
gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor 2>/dev/null || true
if ! python3 -c 'import gi; gi.require_version("WebKit2", "4.1")' 2>/dev/null; then
  echo "Para entrar en Spotify falta WebKitGTK 4.1 para Python:"
  echo "  Arch:    sudo pacman -S python-gobject webkit2gtk-4.1"
  echo "  Fedora:  sudo dnf install python3-gobject webkit2gtk4.1"
  echo "  openSUSE: sudo zypper install python3-gobject typelib-1_0-WebKit2-4_1"
fi
echo "Spotin está instalado. Búscalo en el menú de aplicaciones o escribe: spotin"
'''

QUITAR = '''#!/bin/sh
# Quita lo que puso instalar.sh. La cuenta y los ajustes se quedan en tu carpeta personal.
set -e
if [ "$(id -u)" -ne 0 ]; then exec sudo "$0" "$@"; fi
rm -rf /usr/bin/spotin /usr/lib/spotin /usr/share/doc/spotin /usr/share/applications/spotin.desktop /usr/share/icons/hicolor/*/apps/spotin.png
echo "Spotin se ha quitado."
'''


def archivos(programa):
    texto = lambda p: p.read_bytes().replace(b'\r\n', b'\n')
    salida = [
        ('usr/bin/spotin', programa.read_bytes(), 0o755),
        ('usr/lib/spotin/spotin-cuenta', texto(RAIZ / 'cuenta' / 'spotin-cuenta'), 0o755),
        ('usr/share/applications/spotin.desktop', ESCRITORIO.encode(), 0o644),
        ('usr/share/doc/spotin/copyright', texto(RAIZ.parent / 'LICENSE'), 0o644),
        ('usr/share/doc/spotin/Figtree-OFL.txt', texto(RAIZ / 'ui' / 'fuentes' / 'Figtree-OFL.txt'), 0o644),
    ]
    for p in sorted((RAIZ / 'empaquetar' / 'iconos').glob('*.png')):
        salida.append((f'usr/share/icons/hicolor/{p.stem}x{p.stem}/apps/spotin.png', p.read_bytes(), 0o644))
    return salida


def meter(t, nombre, datos, modo):
    i = tarfile.TarInfo(nombre)
    i.size, i.mode, i.mtime, i.uname, i.gname = len(datos), modo, FECHA, 'root', 'root'
    t.addfile(i, io.BytesIO(datos))


def carpetas(t, nombres):
    hechas = {'.'}
    for n in nombres:
        partes = n.split('/')[:-1]
        for k in range(1, len(partes) + 1):
            c = '/'.join(partes[:k])
            if c not in hechas:
                hechas.add(c)
                i = tarfile.TarInfo(c + '/')
                i.type, i.mode, i.mtime, i.uname, i.gname = tarfile.DIRTYPE, 0o755, FECHA, 'root', 'root'
                t.addfile(i)


def ar(partes):
    """Un .deb es un archivo «ar» con tres partes."""
    b = io.BytesIO(b'')
    b.write(b'!<arch>\n')
    for nombre, datos in partes:
        b.write(f'{nombre:<16}{FECHA:<12}{0:<6}{0:<6}{"100644":<8}{len(datos):<10}`\n'.encode())
        b.write(datos + (b'\n' if len(datos) % 2 else b''))
    return b.getvalue()


def deb(todo):
    cosas = [('./' + n, d, m) for n, d, m in todo]
    datos = io.BytesIO()
    with tarfile.open(fileobj=datos, mode='w', format=tarfile.GNU_FORMAT) as t:
        carpetas(t, [n for n, _, _ in cosas])
        for x in cosas:
            meter(t, *x)
    control = io.BytesIO()
    with tarfile.open(fileobj=control, mode='w', format=tarfile.GNU_FORMAT) as t:
        meter(t, './control', CONTROL.format(version=VERSION, tamano=sum(len(d) for _, d, _ in cosas) // 1024).encode(), 0o644)
        meter(t, './md5sums', ''.join(f'{hashlib.md5(d).hexdigest()}  {n[2:]}\n' for n, d, _ in cosas).encode(), 0o644)
        for n in ('postinst', 'postrm'):
            meter(t, './' + n, TRAS.encode(), 0o755)
    ruta = DIST / f'spotin_{VERSION}_amd64.deb'
    ruta.write_bytes(ar([('debian-binary', b'2.0\n'), ('control.tar.gz', gzip.compress(control.getvalue(), mtime=FECHA)), ('data.tar.xz', lzma.compress(datos.getvalue(), preset=9))]))
    return ruta


def tgz(todo):
    ruta = DIST / f'spotin-{VERSION}-linux-x86_64.tar.gz'
    base = f'spotin-{VERSION}'
    with tarfile.open(ruta, 'w:gz', compresslevel=9, format=tarfile.GNU_FORMAT) as t:
        carpetas(t, [f'{base}/{n}' for n, _, _ in todo])
        for n, d, m in todo:
            meter(t, f'{base}/{n}', d, m)
        meter(t, f'{base}/instalar.sh', INSTALAR.encode(), 0o755)
        meter(t, f'{base}/desinstalar.sh', QUITAR.encode(), 0o755)
    return ruta


if __name__ == '__main__':
    programa = Path(sys.argv[1])
    if programa.read_bytes()[:4] != b'\x7fELF':
        sys.exit(f'{programa} no es un programa de Linux')
    DIST.mkdir(exist_ok=True)
    todo = archivos(programa)
    for ruta in (deb(todo), tgz(todo)):
        print(ruta.name, f'{ruta.stat().st_size / 1e6:.1f} MB', hashlib.sha256(ruta.read_bytes()).hexdigest())

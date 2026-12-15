#!/bin/bash
# Hace 14-spotin.xzm, el módulo de Spotin para PorteuX. Se usa en Ubuntu 24.04, como root.
#   porteux.sh <carpeta usr/ de Spotin> <raíz de PorteuX ya descomprimida> <salida.xzm>
# PorteuX no trae WebKitGTK: se lleva dentro el de Ubuntu, con solo las bibliotecas que a PorteuX le faltan.
set -euo pipefail
usr=$1; raiz=$2; salida=$3
aqui=$(cd "$(dirname "$0")" && pwd)
m=$(mktemp -d)/m
libs=$m/usr/lib/spotin/webkit
de=/usr/lib/x86_64-linux-gnu
mkdir -p "$m" && cp -r "$usr" "$m/usr"
mkdir -p "$libs/girepository-1.0" "$m$de"
mv "$m/usr/lib/spotin/spotin-cuenta" "$m/usr/lib/spotin/spotin-cuenta.py"
cat > "$m/usr/lib/spotin/spotin-cuenta" <<'S'
#!/bin/sh
export LD_LIBRARY_PATH=/usr/lib/spotin/webkit
export GI_TYPELIB_PATH=/usr/lib/spotin/webkit/girepository-1.0
exec python3 -B /usr/lib/spotin/spotin-cuenta.py "$@"
S
# libxml2.so.2 está en PorteuX, pero es más nueva y le faltan funciones que WebKit usa
for l in libwebkit2gtk-4.1.so.0 libjavascriptcoregtk-4.1.so.0 libxml2.so.2; do cp -L "$de/$l" "$libs/$l"; done
for t in WebKit2-4.1 JavaScriptCore-4.1; do cp "$de/girepository-1.0/$t.typelib" "$libs/girepository-1.0/"; done
# Los procesos de WebKit buscan sus cosas justo aquí
cp -r "$de/webkit2gtk-4.1" "$m$de/webkit2gtk-4.1"
rm -f "$m$de/webkit2gtk-4.1/MiniBrowser" "$m$de"/webkit2gtk-4.1/*Driver

# Lo que le falta a PorteuX, hasta que no falte nada
prueba=$raiz/spotin-prueba
for vuelta in 1 2 3 4 5 6 7 8; do
  rm -rf "$prueba" && mkdir -p "$prueba" && cp -r "$libs" "$prueba/webkit" && cp -r "$m$de/webkit2gtk-4.1" "$prueba/procesos"
  faltan=$(chroot "$raiz" /bin/sh -c 'export LD_LIBRARY_PATH=/spotin-prueba/webkit; for f in /spotin-prueba/webkit/*.so* /spotin-prueba/procesos/WebKit*Process /spotin-prueba/procesos/injected-bundle/*.so; do ldd "$f" 2>/dev/null; done' | awk '/not found/{print $1}' | sort -u)
  [ -z "$faltan" ] && break
  for l in $faltan; do
    r=$(ldconfig -p | awk -v l="$l" '$1==l && /x86-64/{print $NF; exit}')
    [ -n "$r" ] || { echo "no encuentro $l"; exit 1; }
    cp -L "$r" "$libs/$l"
  done
  echo "vuelta $vuelta:" $faltan
done
rm -rf "$prueba" && mkdir -p "$prueba" && cp -r "$libs" "$prueba/webkit" && cp -r "$m$de/webkit2gtk-4.1" "$prueba/procesos"
sin=$(chroot "$raiz" /bin/sh -c 'export LD_LIBRARY_PATH=/spotin-prueba/webkit; for f in /spotin-prueba/webkit/*.so* /spotin-prueba/procesos/WebKit*Process /usr/lib64/libgtk-3.so.0; do ldd -r "$f" 2>&1 | grep -E "undefined symbol|version .* not found|not found" | sed "s#^#$(basename $f): #"; done' || true)
[ -z "$sin" ] || { echo "faltan símbolos:"; echo "$sin"; }
rm -rf "$prueba"
strip --strip-unneeded "$libs"/*.so* 2>/dev/null || true
find "$m" -type d -exec chmod 755 {} +; find "$m" -type f -exec chmod 644 {} +
chmod 755 "$m/usr/bin/spotin" "$m/usr/lib/spotin/spotin-cuenta" "$m$de"/webkit2gtk-4.1/WebKit*Process
rm -f "$salida"
mksquashfs "$m" "$salida" -all-root -comp zstd -b 256K -no-xattrs -no-progress -quiet >/dev/null
du -sh "$libs" "$m"; ls -l "$salida"; sha256sum "$salida"

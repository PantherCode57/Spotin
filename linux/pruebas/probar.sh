#!/bin/bash
# Prueba Spotin en un escritorio de mentira: en X11 y en Wayland, con un altavoz que no suena.
#   pruebas/probar.sh <spotin con las pruebas> <carpeta para las fotos>
set -u
prueba=$1
fotos=$2
mkdir -p "$fotos"
mal=0
decir() { echo; echo "== $*"; }
fallo() { echo "MAL  $*"; mal=$((mal + 1)); }
export XDG_RUNTIME_DIR=/tmp/ejecucion-$$
mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
eval "$(dbus-launch --sh-syntax)"

decir "Altavoz"
printf 'pcm.!default { type pulse }\nctl.!default { type pulse }\n' > ~/.asoundrc
pulseaudio --start --exit-idle-time=-1 --daemonize=yes 2>/dev/null
sleep 1
pactl load-module module-null-sink sink_name=mentira >/dev/null && pactl set-default-sink mentira
pactl info | grep -E "Server Name|Default Sink"

decir "Pantalla X11"
export DISPLAY=:99
Xvfb :99 -screen 0 1440x900x24 >/dev/null 2>&1 &
sleep 2
openbox >/dev/null 2>&1 &
sleep 1

decir "Sonido, con un archivo propio"
ffmpeg -loglevel error -y -f lavfi -i "sine=frequency=440:duration=20" -c:a aac -b:a 128k -movflags frag_keyframe+empty_moov+default_base_moof /tmp/tono.m4a
SPOTIN_DATOS=/tmp/sp-sonido timeout 60 "$prueba" --probar-sonido /tmp/tono.m4a > /tmp/sonido.txt 2>&1 || fallo "el sonido"
sort /tmp/sonido.txt | uniq -c | sort -rn | head -8
# Que por el altavoz salga de verdad el tono, y no silencio
( timeout 6 parec -d mentira.monitor --format=s16le --rate=44100 --channels=1 > /tmp/oido.raw ) &
oye=$!
SPOTIN_DATOS=/tmp/sp-sonido timeout 60 "$prueba" --probar-sonido /tmp/tono.m4a >/dev/null 2>&1
wait $oye 2>/dev/null
python3 - <<'PY' || fallo "por el altavoz no sale nada"
import array, sys
a = array.array('h', open('/tmp/oido.raw', 'rb').read()[: 2 * 44100 * 5])
m = max((abs(x) for x in a), default=0)
print('lo más alto que se oye:', m)
sys.exit(0 if m > 300 else 1)
PY

decir "La puerta de Spotify (sin cuenta)"
SPOTIN_DATOS=/tmp/sp-cuenta python3 "$(dirname "$0")/pesar.py" /usr/lib/spotin/spotin-cuenta llaves
cp /tmp/pesar.out /tmp/llaves.json
python3 - <<'EOF' || fallo "las llaves"
import json, sys
t = open('/tmp/llaves.json').read().strip().splitlines()
d = json.loads(t[-1]) if t else {}
# Sin enseñar lo que son
print({k: (len(v) if isinstance(v, str) and k in ('autorizacion', 'cliente') else v) for k, v in d.items()})
sys.exit(0 if d.get('autorizacion') and d.get('cliente') and d.get('cuenta') is False else 1)
EOF

decir "La página para entrar"
SPOTIN_DATOS=/tmp/sp-cuenta timeout 25 /usr/lib/spotin/spotin-cuenta entrar > /tmp/entrar.json 2>/tmp/entrar.err &
sleep 14
import -window root "$fotos/entrar.png" 2>/dev/null || true
wmctrl -l | grep -q "Entrar en Spotify" && echo "bien la ventana está" || fallo "no hay ventana para entrar"
# Cerrarla sin entrar tiene que contestar que no hay cuenta
wmctrl -c "Entrar en Spotify"
sleep 3
pkill -f "spotin-cuenta entrar" 2>/dev/null
cat /tmp/entrar.json
grep -q '"cuenta": false' /tmp/entrar.json || fallo "al cerrar sin entrar no contesta"

decir "Spotify y YouTube de verdad"
mkdir -p /tmp/sp/cache && cp -r /tmp/sp-cuenta /tmp/sp/ 2>/dev/null
SPOTIN_DATOS=/tmp/sp timeout 180 "$prueba" --probar | tee /tmp/probar.txt
grep -q "^bien lista" /tmp/probar.txt || fallo "Spotify no contesta bien"
# Los ordenadores de GitHub no siempre le gustan a YouTube: eso no es un fallo de Spotin
grep "^MAL" /tmp/probar.txt | grep -v -E "YouTube|suena" && fallo "comprobaciones de Spotify"

decir "La interfaz en X11"
echo '{"intro":false,"ancho":1440,"alto":900,"volumen":0.2}' > /tmp/sp/ajustes.json
sed "s#FOTOS#$fotos#g" "$(dirname "$0")/guion.txt" > /tmp/guion.txt
SPOTIN_DATOS=/tmp/sp SPOTIN_GUION=/tmp/guion.txt SLINT_BACKEND=winit-software timeout 240 "$prueba" || fallo "el guion en X11"

decir "La versión que se instala, como se usa"
rm -rf /tmp/sp-real && mkdir -p /tmp/sp-real && cp -r /tmp/sp/cache /tmp/sp-real/ 2>/dev/null
echo '{"intro":true,"ancho":1280,"alto":820,"volumen":0.2}' > /tmp/sp-real/ajustes.json
SPOTIN_DATOS=/tmp/sp-real spotin > /tmp/spotin.log 2>&1 &
pid=$!
sleep 6
import -window root "$fotos/intro.png" 2>/dev/null
sleep 10
import -window root "$fotos/real.png" 2>/dev/null
if kill -0 $pid 2>/dev/null; then
  awk '/^(Pss|Rss|Private_Dirty|Private_Clean):/{printf "%s %.1f MB  ", $1, $2/1024} END{print ""}' /proc/$pid/smaps_rollup
  echo "CPU en reposo:"; a=$(awk '{print $14+$15}' /proc/$pid/stat); sleep 5; b=$(awk '{print $14+$15}' /proc/$pid/stat); echo "$(( (b - a) * 100 / (5 * $(getconf CLK_TCK)) )) %"
  echo "hilos: $(ls /proc/$pid/task | wc -l)"
  SPOTIN_DATOS=/tmp/sp-real timeout 10 spotin; [ "$(pgrep -xc spotin)" = 1 ] && echo "bien al abrirlo otra vez sigue habiendo uno" || fallo "se han abierto dos"
  playerctl -l 2>/dev/null | grep -q spotin && echo "bien los mandos del escritorio lo ven: $(playerctl -p spotin status 2>&1)" || fallo "los mandos del escritorio no lo ven"
  kill $pid; sleep 1
else
  cat /tmp/spotin.log; fallo "la versión instalada se ha cerrado sola"
fi

decir "Wayland"
WAYLAND_DISPLAY= weston --backend=headless --width=1440 --height=900 --socket=wayland-9 --idle-time=0 >/tmp/weston.log 2>&1 &
sleep 3
cat > /tmp/guion-w.txt <<EOF
hasta cargado 25000
espera 1500
foto $fotos/wayland.png
estado
ram wayland
EOF
DISPLAY= WAYLAND_DISPLAY=wayland-9 SPOTIN_DATOS=/tmp/sp SPOTIN_GUION=/tmp/guion-w.txt timeout 60 "$prueba" || { tail -5 /tmp/weston.log; fallo "Wayland"; }

echo
[ $mal -eq 0 ] && echo "Todo bien" || echo "$mal cosas mal"
exit $mal

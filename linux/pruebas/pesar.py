"""Cuánta memoria llega a usar un programa con todos sus hijos (PSS), y cuánto tarda.

    python3 pesar.py programa argumentos…
"""
import os
import subprocess
import sys
import time


def hijos(raiz):
    padre = {}
    for p in filter(str.isdigit, os.listdir('/proc')):
        try:
            padre[int(p)] = int(open(f'/proc/{p}/stat').read().rsplit(')', 1)[1].split()[1])
        except (OSError, IndexError):
            pass
    vivos = {raiz}
    while True:
        mas = {p for p, q in padre.items() if q in vivos} - vivos
        if not mas:
            return vivos
        vivos |= mas


def pss(p):
    try:
        for l in open(f'/proc/{p}/smaps_rollup'):
            if l.startswith('Pss:'):
                return int(l.split()[1])
    except OSError:
        pass
    return 0


t0 = time.time()
p = subprocess.Popen(sys.argv[1:], stdout=open('/tmp/pesar.out', 'w'), stderr=subprocess.DEVNULL)
tope, suma, n = 0, 0, 0
while p.poll() is None:
    m = sum(pss(x) for x in hijos(p.pid))
    tope, suma, n = max(tope, m), suma + m, n + 1
    time.sleep(0.15)
print(f'tarda {time.time() - t0:.1f} s, llega a {tope / 1024:.0f} MB, de media {suma / max(n, 1) / 1024:.0f} MB, sale con {p.returncode}')

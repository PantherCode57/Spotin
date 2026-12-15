"""Hace los iconos de escritorio con el logo aprobado: el vinilo sobre el degradado morado y azul.

Las medidas y los colores son los de SpotinLogo.kt y los de ic_launcher_background.xml.
    python empaquetar/iconos.py
"""
import math
from pathlib import Path
from PIL import Image, ImageDraw

AQUI = Path(__file__).parent
K = 4  # se dibuja a 4x y se reduce, para que los bordes salgan suaves
LADO = 512
TAMANOS = [512, 256, 128, 64, 48, 32]


def degradado(lado, paradas):
    """De la esquina de arriba a la izquierda a la de abajo a la derecha."""
    img = Image.new('RGB', (lado, lado))
    px = []
    for y in range(lado):
        for x in range(lado):
            t = (x + y) / (2 * (lado - 1))
            for (t0, c0), (t1, c1) in zip(paradas, paradas[1:]):
                if t <= t1:
                    k = (t - t0) / (t1 - t0)
                    px.append(tuple(round(a + (b - a) * k) for a, b in zip(c0, c1)))
                    break
    img.putdata(px)
    return img


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


FONDO = [(0, rgb('B14CFF')), (.333, rgb('7B5CFF')), (.667, rgb('2F7BFF')), (1, rgb('45B4FF'))]
TRIANGULO = [(0, rgb('8A2BE8')), (.333, rgb('5B3CE8')), (.667, rgb('1F5FE0')), (1, rgb('2A8CE6'))]


def circulo(d, c, r, **kw):
    d.ellipse([c - r, c - r, c + r, c + r], **kw)


def vinilo(lado):
    img = Image.new('RGBA', (lado, lado), (0, 0, 0, 0))
    d = ImageDraw.Draw(img, 'RGBA')
    c = r = lado / 2
    circulo(d, c, r, fill=(0x10, 0x10, 0x14, 255))
    for i in range(10):
        circulo(d, c, r * (.95 - i * .05), outline=(0x34, 0x34, 0x3E, 255), width=max(1, round(r * .012)))
    brillo = Image.new('RGBA', img.size, (0, 0, 0, 0))
    b = ImageDraw.Draw(brillo)
    for inicio in (-62, 118):
        b.pieslice([0, 0, lado, lado], inicio, inicio + 34, fill=(255, 255, 255, 51))
    img = Image.alpha_composite(img, brillo)
    borde = Image.new('RGBA', img.size, (0, 0, 0, 0))
    circulo(ImageDraw.Draw(borde), c, r, outline=(255, 255, 255, 36), width=round(r * .02))
    img = Image.alpha_composite(img, borde)
    d = ImageDraw.Draw(img)
    lr = r * .4
    circulo(d, c, lr, fill=(0xBA, 0xA6, 0xF6, 255), outline=(0, 0, 0, 255), width=max(1, round(r * .012)))
    t = lr * .46
    mascara = Image.new('L', img.size, 0)
    ImageDraw.Draw(mascara).polygon([(c - t * .55, c - t * .78), (c - t * .55, c + t * .78), (c + t * .85, c)], fill=255)
    color = Image.new('RGB', img.size)
    n = round(lr * 2)
    color.paste(degradado(n, TRIANGULO), (round(c - lr), round(c - lr)))
    img.paste(color, (0, 0), mascara)
    return img


def icono():
    n = LADO * K
    margen = round(n * .045)
    dentro = n - 2 * margen
    base = degradado(LADO, FONDO).resize((dentro, dentro), Image.LANCZOS).convert('RGBA')
    mascara = Image.new('L', (dentro, dentro), 0)
    ImageDraw.Draw(mascara).rounded_rectangle([0, 0, dentro - 1, dentro - 1], radius=round(dentro * .225), fill=255)
    img = Image.new('RGBA', (n, n), (0, 0, 0, 0))
    img.paste(base, (margen, margen), mascara)
    v = round(dentro * .84)
    disco = vinilo(v)
    img.alpha_composite(disco, ((n - v) // 2, (n - v) // 2))
    return img


if __name__ == '__main__':
    grande = icono()
    destino = AQUI / 'iconos'
    destino.mkdir(exist_ok=True)
    for t in TAMANOS:
        grande.resize((t, t), Image.LANCZOS).save(destino / f'{t}.png', optimize=True)


    print('hecho', math.prod(grande.size), 'px')

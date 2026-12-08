#!/usr/bin/env python3
"""Compone el icono de Lienzo en SVG a partir del grafotipo oficial de SesoLibre
(alas + cabeza, assets/images/icono/grafotipo.path, el mismo que usan
sesolibre-games y sesolibre-sonidos) y lo rasteriza con Inkscape.

Variantes:
  familia  fondo de mar profundo como el resto de las apps SesoLibre, marca en
           degradado de agua y, abajo, una ola de pincel con un pez.
  papel    la misma composición sobre papel crema (la propuesta A), marca en tinta.

Salidas (assets/images/icono/): <variante>.svg/.png (1024), y de la elegida:
  icono.svg, fondo.png + primer-plano.png (432, capas adaptativas de Android,
  copiadas a lienzo/android/res/drawable/), ../icono_tienda_512.png.
Uso: python3 tools/icono.py [familia|papel]
"""
import shutil
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
DIR = RAIZ / "assets/images/icono"
TRAZO = (DIR / "grafotipo.path").read_text().strip()
TRANSFORMA = "matrix(1.3333333,0,0,-1.3333333,0,1056) matrix(0.79271731,0,0,0.79271731,-38.456705,414.6568)"
CAJA = (129.0, 13.0, 284.0, 86.0)  # x, y, ancho, alto del grafotipo en sus unidades
PEZ = RAIZ / "assets/sprites/cut/pez_payaso.png"

# Paleta del mar de Lienzo: arena clara → agua → abismo; un acento cálido (pez).
ARENA, AGUA, ABISMO = "#f3e1b0", "#5fd3d8", "#2a8aa6"
PAPEL = "#efe7d4"


def defs(variante):
    x, y, w, h = CAJA
    color = (
        f'<linearGradient id="color" gradientUnits="userSpaceOnUse" x1="180" y1="0" x2="844" y2="0">'
        f'<stop offset="0" stop-color="{ARENA}"/><stop offset="0.5" stop-color="{AGUA}"/><stop offset="1" stop-color="#8fb8ff"/></linearGradient>'
        if variante == "familia"
        else f'<linearGradient id="color" gradientUnits="userSpaceOnUse" x1="180" y1="0" x2="844" y2="0">'
        f'<stop offset="0" stop-color="#1b5f78"/><stop offset="1" stop-color="{ABISMO}"/></linearGradient>'
    )
    return f"""<defs>
  <clipPath id="caja"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath>
  <mask id="marca" maskUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="{h}">
    <g clip-path="url(#caja)"><path transform="{TRANSFORMA}" d="{TRAZO}" fill="#fff" stroke="#fff" stroke-width="1.1" stroke-linejoin="round"/></g>
  </mask>
  {color}
  <radialGradient id="fondo" cx="0.5" cy="0.30" r="0.85">
    <stop offset="0" stop-color="#1f5d78"/><stop offset="0.55" stop-color="#10324a"/><stop offset="1" stop-color="#081a2a"/>
  </radialGradient>
  <radialGradient id="halo" cx="0.5" cy="0.45" r="0.5">
    <stop offset="0" stop-color="{AGUA}" stop-opacity="0.35"/><stop offset="1" stop-color="{AGUA}" stop-opacity="0"/>
  </radialGradient>
  <filter id="brillo" x="-30%" y="-60%" width="160%" height="220%">
    <feGaussianBlur stdDeviation="12" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
  </filter>
  <filter id="suave"><feGaussianBlur stdDeviation="6"/></filter>
  <filter id="grano" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="3"/><feColorMatrix type="saturate" values="0"/><feComponentTransfer><feFuncA type="linear" slope="0.10"/></feComponentTransfer><feBlend in2="SourceGraphic" mode="multiply"/></filter>
</defs>"""


def marca(cx, cy, ancho, brillo=True):
    x, y, w, h = CAJA
    s = ancho / w
    tx, ty = cx - (x + w / 2) * s, cy - (y + h / 2) * s
    f = ' filter="url(#brillo)"' if brillo else ""
    return (
        f'<mask id="m{int(cx)}{int(cy)}" maskUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024">'
        f'<g transform="translate({tx:.3f},{ty:.3f}) scale({s:.5f})"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#fff" mask="url(#marca)"/></g></mask>'
        f'<rect width="1024" height="1024" fill="url(#color)" mask="url(#m{int(cx)}{int(cy)})"{f}/>'
    )


def ola(cy, familia):
    """Trazo de pincel que ondula; encima, el pez payaso de la app."""
    d = f"M150 {cy} C 270 {cy-100}, 350 {cy-100}, 450 {cy} S 630 {cy+100}, 740 {cy} S 870 {cy-80}, 900 {cy-40}"
    sombra = AGUA if familia else ABISMO
    luz = "#ffffff" if familia else "#7fd0d8"
    return (
        f'<path d="{d}" fill="none" stroke="{sombra}" stroke-opacity="0.35" stroke-width="140" stroke-linecap="round" filter="url(#suave)"/>'
        f'<path d="{d}" fill="none" stroke="{AGUA if familia else ABISMO}" stroke-width="110" stroke-linecap="round"/>'
        f'<path d="M190 {cy-60} C 300 {cy-140}, 380 {cy-130}, 470 {cy-50}" fill="none" stroke="{luz}" stroke-opacity="0.55" stroke-width="34" stroke-linecap="round"/>'
        f'<image href="{PEZ}" x="300" y="{cy-290}" width="430" height="259"/>'
    )


def fondo(variante):
    if variante == "familia":
        return '<rect width="1024" height="1024" fill="url(#fondo)"/><ellipse cx="512" cy="430" rx="470" ry="330" fill="url(#halo)"/>'
    return f'<rect width="1024" height="1024" fill="{PAPEL}"/><rect width="1024" height="1024" fill="{PAPEL}" filter="url(#grano)"/>'


def contenido(variante):
    fam = variante == "familia"
    return marca(512, 300, 640, brillo=fam) + ola(700, fam)


def svg(variante, cuerpo, con_fondo=True, escala=1.0):
    g = f'<g transform="translate(512 512) scale({escala}) translate(-512 -512)">{cuerpo}</g>' if escala != 1.0 else cuerpo
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">{defs(variante)}{fondo(variante) if con_fondo else ""}{g}</svg>\n'


def raster(src, dst, px):
    subprocess.run(["inkscape", "-w", str(px), "-h", str(px), "--export-type=png", f"--export-filename={dst}", str(src)], check=True, capture_output=True)


for v in ("familia", "papel"):
    (DIR / f"{v}.svg").write_text(svg(v, contenido(v)))
    raster(DIR / f"{v}.svg", DIR / f"{v}.png", 1024)
elegida = sys.argv[1] if len(sys.argv) > 1 else "familia"
(DIR / "icono.svg").write_text(svg(elegida, contenido(elegida)))
# Adaptativo: el sistema recorta; lo importante cabe en el 66 % central.
(DIR / "fondo.svg").write_text(svg(elegida, "", con_fondo=True))
(DIR / "primer-plano.svg").write_text(svg(elegida, contenido(elegida), con_fondo=False, escala=0.72))
raster(DIR / "fondo.svg", DIR / "fondo.png", 432)
raster(DIR / "primer-plano.svg", DIR / "primer-plano.png", 432)
raster(DIR / "icono.svg", RAIZ / "assets/images/icono_tienda_512.png", 512)
res = RAIZ / "lienzo/android/res/drawable"
shutil.copy(DIR / "fondo.png", res / "ic_launcher_background.png")
shutil.copy(DIR / "primer-plano.png", res / "ic_launcher_foreground.png")
for f in ("fondo.svg", "primer-plano.svg"):
    (DIR / f).unlink()
print("elegida:", elegida, "| salidas en", DIR.relative_to(RAIZ))

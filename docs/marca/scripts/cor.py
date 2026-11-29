#!/usr/bin/env python3
"""Conversões sRGB <-> OKLCH e contraste WCAG 2.x. Só biblioteca padrão.

Uso como comando: python3 cor.py '#3355cc'  -> imprime o valor DTCG da cor.
"""
import json
import math
import re
import sys


def hex_para_srgb(hexa):
    h = str(hexa).strip().lstrip("#")
    if not re.fullmatch(r"[0-9a-fA-F]{3}|[0-9a-fA-F]{6}", h):
        raise ValueError(f"hex inválido: {hexa!r} (esperado #rgb ou #rrggbb)")
    if len(h) == 3:
        h = "".join(c * 2 for c in h)
    return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))


def srgb_para_hex(rgb):
    return "#" + "".join(f"{round(min(1, max(0, c)) * 255):02x}" for c in rgb)


def _linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def _gama(c):
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def _raiz3(x):
    return math.copysign(abs(x) ** (1 / 3), x)


def srgb_para_oklch(rgb):
    r, g, b = (_linear(c) for c in rgb)
    l = _raiz3(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = _raiz3(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = _raiz3(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    L = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s
    a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s
    bb = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
    C = math.hypot(a, bb)
    H = math.degrees(math.atan2(bb, a)) % 360 if C > 1e-7 else 0.0
    return L, C, H


def _oklch_para_srgb_bruto(L, C, H):
    a = C * math.cos(math.radians(H))
    b = C * math.sin(math.radians(H))
    l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
    m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
    s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3
    r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s
    g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s
    bl = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s
    return tuple(_gama(c) if c > 0 else 12.92 * c for c in (r, g, bl))


def cabe_no_srgb(L, C, H, folga=1e-4):
    return all(-folga <= c <= 1 + folga for c in _oklch_para_srgb_bruto(L, C, H))


def encaixar_no_srgb(L, C, H):
    """Reduz só o croma até caber no sRGB: matiz e luminosidade são a
    identidade da rampa e não podem escorregar."""
    if cabe_no_srgb(L, C, H):
        return L, C, H
    baixo, alto = 0.0, C
    for _ in range(40):
        meio = (baixo + alto) / 2
        if cabe_no_srgb(L, meio, H):
            baixo = meio
        else:
            alto = meio
    return L, baixo, H


def oklch_para_hex(L, C, H):
    return srgb_para_hex(_oklch_para_srgb_bruto(*encaixar_no_srgb(L, C, H)))


def luminancia(hexa):
    r, g, b = (_linear(c) for c in hex_para_srgb(hexa))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contraste(hex_a, hex_b):
    a, b = luminancia(hex_a), luminancia(hex_b)
    claro, escuro = max(a, b), min(a, b)
    return (claro + 0.05) / (escuro + 0.05)


def distancia_matiz(h1, h2):
    d = abs(h1 - h2) % 360
    return min(d, 360 - d)


def valor_dtcg(hexa):
    L, C, H = srgb_para_oklch(hex_para_srgb(hexa))
    return {
        "colorSpace": "oklch",
        "components": [round(L, 4), round(C, 4), round(H, 2)],
        "hex": srgb_para_hex(hex_para_srgb(hexa)),
    }


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("uso: python3 cor.py '#rrggbb'")
    try:
        valor = valor_dtcg(sys.argv[1])
        print(json.dumps(valor))
        L, C, _ = valor["components"]
        # Faixa de references/02-desenho.md para seed.brand.
        if not 0.43 <= L <= 0.80:
            print(f"aviso: luminosidade {L:g} fora de 0,43 a 0,80 para semente de marca", file=sys.stderr)
        if not 0.09 <= C <= 0.20:
            print(f"aviso: croma {C:g} fora de 0,09 a 0,20 para semente de marca", file=sys.stderr)
    except ValueError as erro:
        sys.exit(f"erro: {erro}")

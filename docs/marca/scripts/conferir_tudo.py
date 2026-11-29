#!/usr/bin/env python3
"""Roda gerar, contraste e verificar em sequência e para na primeira falha.
É o comando de entrega: código 0 só quando os três passam.

Uso: python3 scripts/conferir_tudo.py
"""
import sys

import contraste
import gerar
import verificar

ETAPAS = (("gerar", gerar.main), ("contraste", contraste.main), ("verificar", verificar.main))


def main(argv):
    for nome, etapa in ETAPAS:
        print(f"== {nome}")
        codigo = etapa([f"{nome}.py", *argv[1:]])
        if codigo:
            print(f"\nparou em {nome} (código {codigo})", file=sys.stderr)
            return codigo
    print("\nOK: gerar, contraste e verificar passaram.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

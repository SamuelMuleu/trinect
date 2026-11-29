#!/usr/bin/env python3
"""Mede os pares texto x fundo declarados em tokens.json nos modos claro e
escuro. Sai com código 1 se algum ficar abaixo do mínimo declarado, se um
papel de cor de texto não for primeiro plano de nenhum par ou se uma
semente não entrar em nenhum par. Com palette.strategy "alto-contraste"
o mínimo de cada par sobe para 7:1 (texto) ou 4,5:1 (o resto).

Uso: python3 scripts/contraste.py
"""
import sys

from fonte import ErroDeToken, Marca


def main(argv=("contraste.py",)):
    try:
        marca = Marca()
        linhas = marca.medir_contraste()
        sem_par = marca.textos_sem_par()
        sem_papel = marca.sementes_sem_par()
    except ErroDeToken as erro:
        print(f"erro: {erro}", file=sys.stderr)
        return 2
    if not linhas:
        print("erro: nenhum par declarado em $extensions['kit.marca'].contrast", file=sys.stderr)
        return 2
    falhas = 0
    largura = max(len(f"{l['fg']} / {l['bg']}") for l in linhas)
    print(f"{'par (texto / fundo)':<{largura}}  mín   claro  escuro")
    for l in linhas:
        marcas = []
        for modo in ("light", "dark"):
            ok = l[modo] >= l["min"]
            falhas += not ok
            marcas.append(f"{l[modo]:5.2f}{' ' if ok else '!'}")
        par = f"{l['fg']} / {l['bg']}"
        print(f"{par:<{largura}}  {l['min']:<4g}  {marcas[0]} {marcas[1]}")
    for caminho in sem_par:
        print(f"FALHA: {caminho} é cor de texto e não tem par declarado em "
              "$extensions['kit.marca'].contrast: declare o fundo em que ela é usada", file=sys.stderr)
    for nome in sem_papel:
        print(f"FALHA: seed.{nome} não aparece em nenhum par de contraste: aponte um papel para "
              f"color.{nome}.* e declare o par, ou tire a semente", file=sys.stderr)
    if falhas:
        print(f"\nFALHA: {falhas} medição(ões) abaixo do mínimo (marcadas com !).", file=sys.stderr)
    if falhas or sem_par or sem_papel:
        return 1
    print(f"\nOK: {len(linhas)} pares, {len(linhas) * 2} medições, todas no mínimo ou acima.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

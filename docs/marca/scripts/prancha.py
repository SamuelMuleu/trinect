#!/usr/bin/env python3
"""Monta uma prancha de comparação em HTML: de uma a quatro colunas, cada
uma com um candidato de símbolo e, quando houver, uma direção visual de
scripts/direcoes.json aplicada (fontes, raios, traço, rampa de cada
semente, botão). Serve às duas escolhas que o usuário faz vendo imagem:
a direção e o símbolo.

Cada símbolo aparece em 128, 32 e 16 px sobre claro e escuro e passa por
quatro testes: desfocado, espelhado, girado 180 graus e invertido.

A prancha é arquivo temporário, fora da pasta da marca: tem estilo
inline e não passa por verificar.py.

Uso: python3 scripts/prancha.py pedido.json > /tmp/prancha.html

pedido.json:
  { "marca": "Nome", "frase": "O que é, em uma frase",
    "pranchas": [ { "direcao": "geometrica", "sementes": ["#6f41c1"],
                    "simbolo": "candidato-a.svg", "motivo": "Por que serve" } ] }
`direcao`, `sementes` e `simbolo` são opcionais; caminhos de símbolo são
relativos ao pedido.
"""
import html
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

import cor
from fonte import KIT, PASSOS, ErroDeToken, papeis_da_semente, rampa, rampa_neutra

TINTA_PADRAO = "#6b6b6b"
ESTILO = """
*{box-sizing:border-box}body{margin:0;padding:24px;font:16px/1.5 system-ui,sans-serif;background:#fff;color:#111}
h1{font-size:20px;margin:0 0 4px}.frase{margin:0 0 24px;color:#555}
.pranchas{display:grid;grid-template-columns:repeat(var(--colunas),minmax(0,1fr));gap:24px}
.prancha{border:1px solid #bbb;padding:20px;display:grid;gap:16px;align-content:start;background:var(--papel);color:var(--tinta)}
.prancha h2{margin:0;font-size:14px;font-family:system-ui,sans-serif}.motivo{margin:0;font-size:14px}
.tamanhos{display:flex;gap:20px;align-items:flex-end;padding:16px;color:var(--marca)}
.tamanhos.escuro{background:var(--noite);color:var(--marca-clara)}
.tamanhos svg{flex:none}.t128{height:128px}.t32{height:32px}.t16{height:16px}
.testes{display:grid;grid-template-columns:repeat(4,1fr);gap:8px;font-size:12px;text-align:center}
.testes div{padding:8px 4px;border:1px solid #bbb}.testes svg{width:56px;height:56px;display:block;margin:0 auto 4px}
.desfoque svg{filter:blur(3px)}.espelho svg{transform:scaleX(-1)}.giro svg{transform:rotate(180deg)}
.testes .invertido{background:#000;color:#fff}
.titulo{font-family:var(--display);font-weight:var(--peso);font-size:calc(16px * var(--razao) * var(--razao) * var(--razao) * var(--razao));line-height:1.1;margin:0;text-transform:var(--caixa)}
.sub{font-family:var(--display);font-weight:var(--peso);font-size:calc(16px * var(--razao) * var(--razao));margin:0;text-transform:var(--caixa)}
.corpo{font-family:var(--body);margin:0}
.rampa{display:flex;height:40px}.rampa span{flex:1}.legenda{font:12px ui-monospace,monospace;margin:4px 0 0}
.pecas{display:flex;gap:12px;align-items:center;flex-wrap:wrap}
.botao{font:inherit;font-family:var(--body);font-weight:700;min-height:44px;padding:0 24px;border-radius:var(--raio-controle);border:var(--traco) solid var(--tinta);background:transparent;color:var(--tinta)}
.botao.principal{background:var(--acao);color:var(--sobre-acao);border-color:var(--acao)}
.cartao{font-family:var(--body);font-size:14px;border:var(--traco) solid var(--borda);border-radius:var(--raio-caixa);padding:12px 16px;background:var(--superficie)}
.ficha{font:12px/1.6 ui-monospace,monospace;margin:0;color:#444;background:#fff;padding:8px}
"""


def miolo_do_svg(caminho):
    svg = caminho.read_text(encoding="utf-8")
    achado = re.search(r'<svg[^>]*viewBox="([^"]+)"[^>]*>(.*)</svg>', svg, re.S)
    if not achado:
        raise ErroDeToken(f"{caminho} precisa de um <svg> com viewBox")
    return achado.group(1), achado.group(2)


def desenho(caixa, miolo, classe):
    return f'<svg class="{classe}" viewBox="{caixa}" aria-hidden="true">{miolo}</svg>'


def instalada(familia):
    """True quando fc-list acha a família; sem fc-list, não dá para saber."""
    if not shutil.which("fc-list"):
        return True
    saida = subprocess.run(["fc-list", ":", "family"], capture_output=True, text=True).stdout
    return familia.lower() in {nome.strip().lower() for linha in saida.splitlines() for nome in linha.split(",")}


def pilha(nomes):
    return ", ".join(n if re.fullmatch(r"[A-Za-z-]+", n) else f"'{n}'" for n in nomes)


def prancha(pedido, pasta, direcoes):
    partes = []
    direcao = direcoes.get(pedido.get("direcao"))
    if pedido.get("direcao") and not direcao:
        raise ErroDeToken(f"direção desconhecida: {pedido['direcao']!r}; as de direcoes.json são: {', '.join(direcoes)}")
    direcao = direcao or {"titulo": "", "display": ["system-ui", "sans-serif"], "body": ["system-ui", "sans-serif"],
                          "peso": 700, "caixa": "normal", "razao": 1.25, "raio": {"control": 8, "container": 8},
                          "traco": 1, "neutro": 0}
    sementes = pedido.get("sementes") or [TINTA_PADRAO]
    rampas = []
    for hexa in sementes:
        try:
            lch = cor.srgb_para_oklch(cor.hex_para_srgb(hexa))
        except ValueError as erro:
            raise ErroDeToken(str(erro)) from None
        rampas.append((hexa, *rampa(*lch, hexa)))
    matiz = cor.srgb_para_oklch(cor.hex_para_srgb(sementes[0]))[2]
    neutros = rampa_neutra(matiz, direcao["neutro"])
    apelidos, acao = papeis_da_semente("brand", rampas[0][1], rampas[0][2], neutros)
    marca = rampas[0][1]

    def n(passo):
        return neutros[str(passo)]["$value"]["hex"]

    variaveis = {
        "--papel": n(50), "--superficie": n(0), "--tinta": n(900), "--borda": n(300), "--noite": n(950),
        "--marca": marca[str(acao)]["$value"]["hex"], "--marca-clara": marca["300"]["$value"]["hex"],
        "--acao": marca[str(acao)]["$value"]["hex"],
        "--sobre-acao": n(apelidos["on-action"]["$value"].strip("{}").split(".")[-1]),
        "--display": pilha(direcao["display"]), "--body": pilha(direcao["body"]),
        "--peso": direcao["peso"], "--razao": direcao["razao"],
        "--caixa": "uppercase" if direcao["caixa"] == "versal" else "none",
        "--raio-controle": f"{direcao['raio']['control']}px", "--raio-caixa": f"{direcao['raio']['container']}px",
        "--traco": f"{direcao['traco']}px",
    }
    estilo = html.escape(";".join(f"{chave}:{valor}" for chave, valor in variaveis.items()), quote=True)
    partes.append(f'<section class="prancha" style="{estilo}">')
    partes.append(f"<h2>{html.escape(pedido.get('rotulo') or direcao['titulo'] or 'Candidato ' + pedido['letra'])}</h2>")
    if pedido.get("motivo"):
        partes.append(f'<p class="motivo">{html.escape(pedido["motivo"])}</p>')
    if pedido.get("simbolo"):
        caixa, miolo = miolo_do_svg(pasta / pedido["simbolo"])
        tamanhos = "".join(desenho(caixa, miolo, t) for t in ("t128", "t32", "t16"))
        partes.append(f'<div class="tamanhos">{tamanhos}</div><div class="tamanhos escuro">{tamanhos}</div>')
        testes = (("desfoque", "desfocado"), ("espelho", "espelhado"), ("giro", "180 graus"), ("invertido", "invertido"))
        partes.append('<div class="testes">' + "".join(
            f'<div class="{classe}">{desenho(caixa, miolo, "")}{rotulo}</div>' for classe, rotulo in testes) + "</div>")
    if pedido.get("direcao"):
        nome = html.escape(str(pedido.get("marca", "")))
        frase = html.escape(str(pedido.get("frase", "")))
        partes.append(f'<p class="titulo">{nome}</p><p class="sub">{frase}</p>'
                      f'<p class="corpo">{frase.rstrip(".")}. Texto corrido na fonte de leitura, com algarismos: 0123456789.</p>')
        ausentes = [f for f in (direcao["display"][0], direcao["body"][0]) if not instalada(f)]
        if ausentes:
            partes.append(f'<p class="motivo">Fora desta máquina: {html.escape(", ".join(dict.fromkeys(ausentes)))}. '
                          'A amostra usa o substituto da pilha.</p>')
    if pedido.get("sementes"):
        for hexa, passos, ancora in rampas:
            faixa = "".join(f'<span style="background:{passos[str(p)]["$value"]["hex"]}"></span>' for p in PASSOS)
            partes.append(f'<div><div class="rampa">{faixa}</div><p class="legenda">{html.escape(hexa)}, âncora {ancora}</p></div>')
    if pedido.get("direcao"):
        partes.append('<div class="pecas"><button class="botao principal">Ação principal</button>'
                      '<button class="botao">Secundária</button><span class="cartao">Cartão</span></div>')
        partes.append(f'<p class="ficha">título: {html.escape(direcao["display"][0])}, peso {direcao["peso"]}<br>'
                      f'texto: {html.escape(direcao["body"][0])}<br>razão {direcao["razao"]:g}, '
                      f'raios {direcao["raio"]["control"]} e {direcao["raio"]["container"]} px, traço {direcao["traco"]} px<br>'
                      f'paleta: {" ou ".join(direcao["paleta"])}<br>movimento: {html.escape(direcao["movimento"])}<br>'
                      f'logo: {", ".join(direcao["arquetipos"])}</p>')
    partes.append("</section>")
    return "\n".join(partes)


def main(argv):
    if len(argv) != 2:
        print("uso: python3 prancha.py pedido.json > prancha.html", file=sys.stderr)
        return 2
    try:
        caminho = Path(argv[1])
        pedido = json.loads(caminho.read_text(encoding="utf-8"))
        direcoes = json.loads((KIT / "scripts" / "direcoes.json").read_text(encoding="utf-8"))
        pranchas = pedido.get("pranchas") if isinstance(pedido, dict) else None
        if not isinstance(pranchas, list) or not 1 <= len(pranchas) <= 4:
            raise ErroDeToken("pedido.json precisa de 'pranchas' com uma a quatro entradas")
        colunas = [prancha({**pedido, **p, "letra": "ABCD"[i]}, caminho.parent, direcoes) for i, p in enumerate(pranchas)]
    except (ErroDeToken, OSError, ValueError, KeyError) as erro:
        print(f"erro: {erro}", file=sys.stderr)
        return 2
    titulo = html.escape(str(pedido.get("marca", "Prancha")))
    print(f'<!doctype html>\n<html lang="pt-BR"><head><meta charset="utf-8"><title>{titulo}: prancha</title>'
          f"<style>{ESTILO}.pranchas{{--colunas:{len(colunas)}}}</style></head><body>"
          f"<h1>{titulo}</h1><p class=\"frase\">{html.escape(str(pedido.get('frase', '')))}</p>"
          f'<div class="pranchas">\n' + "\n".join(colunas) + "\n</div></body></html>")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

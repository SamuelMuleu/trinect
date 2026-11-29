#!/usr/bin/env python3
"""Verificações que o manual precisa passar antes da entrega: arquivos
gerados em dia, CSS sem cor literal nem variável inexistente, papel de
texto com par de contraste, símbolo e nome em SVG sem cor literal, sem
<text> e com viewBox, política de conteúdo sem 'unsafe-inline', nenhum
recurso de rede, nenhuma âncora quebrada, duração e curva só por token,
animação infinita só fora de prefers-reduced-motion e fonte com licença
livre registrada.

Sai com código 1 se alguma falhar. O contraste de cada par é medido por
contraste.py; conferir_tudo.py roda os dois depois de gerar.

Uso: python3 scripts/verificar.py
"""
import json
import re
import shutil
import subprocess
import sys
from xml.etree import ElementTree

import gerar
from fonte import KIT, ErroDeToken, Marca

NOMES_DE_COR = """
aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown
burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan
darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid
darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet
deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro
ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki
lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow
lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray
lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine
mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise
mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab
orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru
pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown
seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan
teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen
""".split()
# O nome só conta como cor quando é palavra inteira do valor: `--text-on-gold`
# e `tan(` não são cor.
COR_LITERAL = re.compile(
    r"#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|oklch|oklab|lab|lch|hwb|color)\(|"
    r"(?<![\w-])(?:" + "|".join(NOMES_DE_COR) + r")(?![\w(-])", re.I)
TEMPO_LITERAL = re.compile(r"(?<![\w-])\d*\.?\d+m?s\b")
CURVA_LITERAL = re.compile(
    r"\b(?:cubic-bezier|linear|steps)\(|(?<![\w-])(?:ease(?:-in)?(?:-out)?|linear|step-(?:start|end))(?![\w(-])")
SEM_PREFERENCIA = re.compile(r"prefers-reduced-motion\s*:\s*no-preference")
# Atraso escrito em número: depois de uma função anônima ou de um nome de
# função passado a setTimeout.
TEMPO_LITERAL_NO_JS = re.compile(r"(?:\}|setTimeout\s*\(\s*[\w.$]+)\s*,\s*[1-9]\d*\s*\)")
MOVIMENTO_NO_JS = re.compile(r"requestAnimationFrame|\.animate\(|setTimeout|classList\.add")
RECURSO_DE_REDE = re.compile(
    r"""(?:\bsrc\s*=|\bsrcset\s*=|url\(|@import|<link\b[^>]*\bhref\s*=|<use\b[^>]*\bhref\s*=)\s*["']?\s*(?:https?:)?//""",
    re.I)
ATRIBUTOS_DE_COR = ("fill", "stroke", "color", "stop-color", "flood-color")
FAMILIAS_GENERICAS = re.compile(r"system-ui|-apple-system|ui-[a-z-]+|serif|sans-serif|monospace|cursive")
LICENCAS_LIVRES = ("OFL-1.1", "Apache-2.0", "UFL-1.0", "MIT", "CC0-1.0", "Bitstream-Vera")
# Só estes são escritos à mão; o resto da pasta sai de gerar.py.
FOLHAS = ("manual.css", "movimento.css")
SCRIPTS = ("manual.js", "movimento.js")


def sem_comentarios(texto):
    return re.sub(r"/\*.*?\*/", "", texto, flags=re.S)


def regras(css):
    """(contexto, declarações) de cada bloco sem bloco dentro. O contexto
    é a pilha de prelúdios: at-rules de fora e o seletor."""
    pilha, saida, inicio = [], [], 0
    css = sem_comentarios(css)
    for chave in re.finditer(r"[{}]", css):
        trecho, inicio = css[inicio:chave.start()], chave.end()
        if chave.group() == "{":
            pilha.append(" ".join(trecho.split(";")[-1].split()))
            continue
        pares = [d.partition(":") for d in trecho.split(";") if ":" in d]
        if pilha and pares:
            saida.append((tuple(pilha), [(p.strip(), v.replace("!important", "").strip()) for p, _, v in pares]))
        if pilha:
            pilha.pop()
    return saida


def _sem_funcoes(valor):
    """O valor sem var() e calc(): sobra o que foi escrito à mão."""
    anterior = None
    while anterior != valor:
        anterior, valor = valor, re.sub(r"\b(?:var|calc)\([^()]*\)", " ", valor)
    return valor


def ler(marca, nome):
    return (marca.manual / nome).read_text(encoding="utf-8")


def generico(seletor, prop, valor):
    """Padrões que fazem a peça parecer modelo pronto em vez de marca."""
    if prop == "box-shadow" and re.search(r"inset\s+-?(?:[2-9]|\d{2,})(?:\.\d+)?px\s+0\s+0\s", valor):
        yield "é faixa lateral de cor (use borda inteira ou só o fundo)"
    if prop == "box-shadow" and "inset" not in valor and re.search(r"--(?:logo-color|brand|action)", valor):
        yield "é sombra na cor da marca (sombra é neutra ou não existe)"
    if prop == "transform" and ":hover" in seletor and "translateY(-" in valor:
        yield "levanta a peça no hover (mude cor ou borda)"


def movimento_literal(prop, valor, quadro):
    """Deslocamento e escala de animação vêm de --motion-*, que zeram com
    menos movimento; escrito à mão, continua mexendo."""
    solto = _sem_funcoes(valor)
    if (prop == "translate" or "translate" in solto) and re.search(r"\d(?:px|r?em)\b", solto):
        yield "tem deslocamento literal (use var(--motion-distance-*))"
    if quadro and (prop == "scale" and re.search(r"\d", solto) or re.search(r"scale\(\s*[\d.]", solto)):
        yield "tem escala literal (use var(--motion-scale-*))"


def checar_css(marca):
    """Cor, duração e curva só por token; laço infinito só para quem não
    pediu menos movimento."""
    erros = []
    for nome in FOLHAS:
        for contexto, pares in regras(ler(marca, nome)):
            quadro = any(c.startswith("@keyframes") for c in contexto)
            onde = f"{nome}: {contexto[0] if quadro else contexto[-1]}"
            erros += [f"{onde} {{ {prop}: {valor} }} {motivo}" for prop, valor in pares
                      for motivo in movimento_literal(prop, valor, quadro)]
            if quadro:
                continue
            for prop, valor in pares:
                solto = _sem_funcoes(valor)
                if COR_LITERAL.search(solto):
                    erros.append(f"{onde} {{ {prop}: {valor} }} tem cor literal (use um token de cor)")
                movimento = re.match(r"transition|animation", prop)
                if (movimento or prop.startswith("--")) and TEMPO_LITERAL.search(solto):
                    erros.append(f"{onde} {{ {prop}: {valor} }} tem duração literal (use var(--duration-*))")
                if movimento and CURVA_LITERAL.search(solto):
                    erros.append(f"{onde} {{ {prop}: {valor} }} tem curva literal (use var(--easing-*))")
                if (prop in ("animation", "animation-iteration-count") and "infinite" in solto
                        and not any(SEM_PREFERENCIA.search(c) for c in contexto)):
                    erros.append(f"{onde} repete sem fim fora de @media (prefers-reduced-motion: no-preference)")
                erros += [f"{onde} {{ {prop}: {valor} }} {motivo}" for motivo in generico(contexto[-1], prop, valor)]
    return erros


def checar_variaveis(marca):
    definidas = set()
    textos = {nome: sem_comentarios(ler(marca, nome)) for nome in (*FOLHAS, "tokens.css", "gerado.css")}
    for texto in textos.values():
        definidas.update(re.findall(r"(--[\w-]+)\s*:", texto))
    erros = []
    for nome, texto in textos.items():
        # var(--x, reserva) tem valor mesmo sem --x: só a sem reserva precisa existir.
        for usada in sorted(set(re.findall(r"var\((--[\w-]+)\s*\)", texto)) - definidas):
            erros.append(f"{nome} usa {usada}, que não existe em tokens.css nem nas folhas do manual")
    return erros


def checar_js(marca):
    erros = []
    node = shutil.which("node")
    if not node:
        print("aviso: node não encontrado; a sintaxe de manual.js e movimento.js não foi conferida",
              file=sys.stderr)
    for nome in SCRIPTS:
        js = re.sub(r"//[^\n]*", "", sem_comentarios(ler(marca, nome)))
        if node:
            sintaxe = subprocess.run([node, "--check", str(marca.manual / nome)],
                                     capture_output=True, text=True)
            if sintaxe.returncode:
                # A saída do node termina com o banner da versão: a causa é a
                # linha "SyntaxError: ..." e a primeira linha traz arquivo:linha.
                saida = (sintaxe.stderr or sintaxe.stdout).strip().splitlines()
                causa = next((l for l in saida if re.match(r"\w*Error\b", l)), "node --check falhou")
                linha = re.search(r":(\d+)$", saida[0]) if saida else None
                erros.append(f"{nome}{':' + linha.group(1) if linha else ''} tem erro de sintaxe: {causa}")
        for padrao, motivo in ((TEMPO_LITERAL_NO_JS, "atraso em número"),
                               (re.compile(r"cubic-bezier\(|\blinear\(|\bsteps\("), "curva literal")):
            for trecho in sorted({m.group(0) for m in padrao.finditer(js)}):
                erros.append(f"{nome} tem {motivo} ({trecho.strip()}): leia o token com getComputedStyle")
        if MOVIMENTO_NO_JS.search(js) and "prefers-reduced-motion" not in js:
            erros.append(f"{nome} anima e não consulta prefers-reduced-motion")
    return erros


def checar_pintura(arquivo, raiz):
    """Toda cor de símbolo e nome é currentColor: as versões de cor fixa
    saem da troca dele, e quem usa o desenho decide a cor."""
    erros = []
    for no in raiz.iter():
        for atributo in ATRIBUTOS_DE_COR:
            if no.get(atributo, "none") not in ("none", "currentColor"):
                erros.append(f'{arquivo} tem {atributo}="{no.get(atributo)}": use currentColor')
        if "style" in no.attrib:
            erros.append(f"{arquivo} tem atributo style: use fill e stroke")
    return erros


# Parâmetros de cada comando de path; em A, raio de eixo, rotação e as
# duas bandeiras não são coordenadas da malha.
PARAMETROS = {"M": 2, "L": 2, "H": 1, "V": 1, "C": 6, "S": 4, "Q": 4, "T": 2, "A": 7, "Z": 0}
FORA_DA_MALHA = {"A": (2, 3, 4)}


def coordenadas_do_path(d):
    """(comando, valor) de cada número de d que cai na malha."""
    pedacos = re.findall(r"[A-Za-z]|[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?", d)
    comando, i, saida = None, 0, []
    for pedaco in pedacos:
        if pedaco.isalpha():
            comando, i = pedaco.upper(), 0
            if comando not in PARAMETROS:
                raise ValueError(f"comando {pedaco} desconhecido")
            continue
        if comando is None or PARAMETROS[comando] == 0:
            raise ValueError(f"número {pedaco} fora de comando")
        if i % PARAMETROS[comando] not in FORA_DA_MALHA.get(comando, ()):
            saida.append((comando, pedaco))
        i += 1
    return saida


def checar_malha(arquivo, raiz, x):
    """No máximo quatro formas simples, e toda medida múltiplo de X/2."""
    if not isinstance(x, (int, float)) or x <= 0:
        return [f"{arquivo}: logo.construcao.x precisa ser positivo para validar a malha"]
    erros = []
    elementos = [no for no in raiz.iter() if no is not raiz
                 and no.tag.rsplit("}", 1)[-1] not in ("g", "title", "desc")]
    if len(elementos) > 4:
        erros.append(f"{arquivo}: use no máximo quatro formas")
    for no in elementos:
        tag = no.tag.rsplit("}", 1)[-1]
        if tag not in ("path", "circle", "rect", "line"):
            erros.append(f"{arquivo}: forma <{tag}> não permitida; use path, circle, rect ou line")
            continue
        medidas = [(a, no.get(a)) for a in ("cx", "cy", "r", "x", "y", "width", "height", "x1", "y1",
                                             "x2", "y2", "stroke-width") if no.get(a) is not None]
        if tag == "path":
            try:
                medidas += [(f"d ({c})", v) for c, v in coordenadas_do_path(no.get("d", ""))]
            except ValueError as erro:
                erros.append(f"{arquivo}: d do path não pôde ser lido ({erro})")
        for atributo, valor in medidas:
            try:
                passos = float(valor) / (x / 2)
            except ValueError:
                erros.append(f"{arquivo}: {atributo} precisa ser numérico para conferir a malha")
                continue
            if abs(passos - round(passos)) > 1e-7:
                erros.append(f"{arquivo}: {atributo}={valor} não é múltiplo de X/2 (X={x})")
    return erros


def checar_desenhos(marca):
    erros = []
    nomes = ["simbolo", "nome"]
    if (marca.manual / "assets" / f"{gerar.REDUZIDO}.svg").is_file():
        nomes.append(gerar.REDUZIDO)
    for nome in nomes:
        arquivo = f"assets/{nome}.svg"
        caminho = marca.manual / arquivo
        if not caminho.is_file():
            erros.append(f"{arquivo} não existe")
            continue
        svg = caminho.read_text(encoding="utf-8")
        if re.search(r"<(?:text|tspan)\b", svg):
            erros.append(f"{arquivo} tem <text>: desenhe as letras ou converta em curvas com scripts/curvas.py")
        if not re.search(r'viewBox="0 0 [\d.]+ [\d.]+"', svg):
            erros.append(f'{arquivo} precisa de viewBox="0 0 largura altura"')
        if "<style" in svg or "font-family" in svg:
            erros.append(f"{arquivo} não pode trazer estilo nem depender de fonte")
        try:
            raiz = ElementTree.fromstring(svg)
            erros += checar_pintura(arquivo, raiz)
            if nome == "simbolo":
                erros += checar_malha(arquivo, raiz, marca.config.get("logo", {}).get("construcao", {}).get("x"))
        except ElementTree.ParseError as erro:
            erros.append(f"{arquivo} não é XML bem formado: {erro}")
    return erros


def checar_pagina(marca):
    erros = []
    pagina = ler(marca, "index.html")
    politica = re.search(r"""<meta[^>]*http-equiv=["']Content-Security-Policy["'][^>]*>""", pagina, re.I)
    if not politica or "default-src 'none'" not in politica.group(0) or "unsafe-" in politica.group(0):
        erros.append("index.html precisa da Content-Security-Policy com default-src 'none' e sem 'unsafe-inline'")
    if re.search(r"<script\b(?![^>]*\bsrc\s*=)", pagina, re.I) or re.search(r"<style\b|\sstyle\s*=", pagina):
        erros.append("index.html tem script ou estilo inline: a política de conteúdo bloqueia")
    for atributo in sorted(set(re.findall(r"<[a-zA-Z][^>]*?\s(on[a-z]+)\s*=", pagina))):
        erros.append(f"index.html tem o atributo {atributo}: registre o evento em manual.js")
    for atributo, _, valor in re.findall(r"""\s(fill|stroke|stop-color|flood-color|color)\s*=\s*(["'])(.*?)\2""", pagina):
        if valor not in ("none", "currentColor") and not valor.startswith("url(#"):
            erros.append(f'index.html tem {atributo}="{valor}": use currentColor e uma classe')
    for nome in gerar.BLOCOS:
        if pagina.count(f"<!-- gerado:{nome} -->") != 1 or pagina.count(f"<!-- /gerado:{nome} -->") != 1:
            erros.append(f"index.html precisa de um par <!-- gerado:{nome} --> ... <!-- /gerado:{nome} -->")
    return erros


def checar_ancoras(marca):
    pagina = ler(marca, "index.html")
    ids = re.findall(r'\bid="([^"]+)"', pagina)
    erros = [f'index.html repete id="{i}"' for i in sorted({i for i in ids if ids.count(i) > 1})]
    internos = set(re.findall(r'\bhref="#([^"]*)"', pagina)) | set(re.findall(r"url\(#([^)]+)\)", pagina))
    erros += [f"index.html aponta para #{alvo}, que não existe na página" for alvo in sorted(internos - set(ids))]
    for alvo in sorted(set(re.findall(r'\b(?:href|src|data-baixar)="([^"#:]+)"', pagina))):
        if not (marca.manual / alvo).is_file():
            erros.append(f"index.html aponta para {alvo}, que não existe em manual/")
    return erros


def checar_rede(marca):
    """O manual abre de file:// e sem rede. Link de navegação para fora é
    permitido; recurso carregado de fora, não."""
    erros = []
    manual = marca.manual
    for caminho in [manual / "index.html", *sorted(manual.glob("*.css")), *sorted(manual.glob("*.js")),
                    *sorted((manual / "assets").glob("*.svg"))]:
        for numero, linha in enumerate(caminho.read_text(encoding="utf-8").splitlines(), 1):
            if RECURSO_DE_REDE.search(linha):
                erros.append(f"{caminho.relative_to(marca.raiz)}:{numero} carrega recurso de rede")
    return erros


def checar_fontes(marca):
    """Família que abre uma pilha de font.family e não é do sistema precisa
    de licença livre registrada em kit.marca.fontes."""
    registro = {e.get("familia"): e for e in marca.config.get("fontes", []) if isinstance(e, dict)}
    conhecidas = json.loads((KIT / "scripts" / "fontes-livres.json").read_text(encoding="utf-8"))
    erros = []
    for caminho, token in marca.tokens.items():
        if token["tipo"] != "fontFamily" or marca.e_semantico(caminho):
            continue
        pilha = token["valor"] if isinstance(token["valor"], list) else [token["valor"]]
        primeira = str(pilha[0])
        if FAMILIAS_GENERICAS.fullmatch(primeira):
            continue
        licenca = registro.get(primeira, {}).get("licenca")
        if licenca not in LICENCAS_LIVRES:
            erros.append(f"{caminho} abre com '{primeira}' sem licença livre em $extensions['kit.marca'].fontes")
        elif conhecidas.get(primeira, licenca) != licenca:
            erros.append(f"fontes: '{primeira}' está como {licenca}, mas fontes-livres.json diz {conhecidas[primeira]}")
    return erros


def checar_arquivos_gerados(marca):
    return [f"{caminho.relative_to(marca.raiz)} está defasado: rode scripts/gerar.py"
            for caminho, esperado in gerar.saidas(marca).items()
            if not caminho.exists() or caminho.read_text(encoding="utf-8") != esperado]


def main(argv=("verificar.py",)):
    try:
        marca = Marca()
        erros = (checar_arquivos_gerados(marca) + checar_css(marca) + checar_variaveis(marca) + checar_js(marca)
                 + [f"{c} é cor de texto sem par em $extensions['kit.marca'].contrast" for c in marca.textos_sem_par()]
                 + checar_desenhos(marca) + checar_pagina(marca) + checar_ancoras(marca) + checar_rede(marca)
                 + checar_fontes(marca))
    except (ErroDeToken, OSError) as erro:
        print(f"erro: {erro}", file=sys.stderr)
        return 2
    for erro in erros:
        print(f"FALHA: {erro}", file=sys.stderr)
    if erros:
        print(f"\nFALHA: {len(erros)} verificação(ões).", file=sys.stderr)
        return 1
    print("OK: gerados em dia; cor, duração e curva só por token; variáveis existentes; laço só sem "
          "reduced-motion; sem faixa lateral, sombra colorida nem hover que levanta; pares de contraste declarados; símbolo e nome em SVG limpo; política de conteúdo, "
          "sem rede e sem âncora quebrada; fontes com licença.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

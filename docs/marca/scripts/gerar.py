#!/usr/bin/env python3
"""Gera, a partir de tokens.json e de manual/assets/{simbolo,nome}.svg:
manual/tokens.css (claro e escuro), manual/gerado.css,
manual/downloads/tokens.json (com as rampas resolvidas), os logos compostos
e o favicon em manual/assets/, as versões de cor fixa e o logo animado em
manual/downloads/ e os blocos <!-- gerado:* --> de manual/index.html.

Uso: python3 scripts/gerar.py
"""
import html
import json
import math
import re
import sys
from xml.etree import ElementTree

import cor
from fonte import ErroDeToken, Marca

COMPOSICOES = ("simbolo+nome", "nome")
REDUZIDO = "simbolo-reduzido"
AVISO = "Gerado por scripts/gerar.py a partir de tokens.json. Não edite: altere a fonte e gere de novo."


def nome_css(caminho):
    return "--" + caminho.replace(".", "-")


def _numero(x):
    return f"{x:g}"


def valor_css(marca, tipo, valor):
    alvo = marca.alvo(valor)
    if alvo:
        return f"var({nome_css(alvo)})"
    if tipo == "color":
        return valor["hex"]
    if tipo in ("dimension", "duration"):
        return _numero(valor["value"]) + valor["unit"]
    if tipo == "fontFamily":
        nomes = valor if isinstance(valor, list) else [valor]
        return ", ".join(n if re.fullmatch(r"[A-Za-z-]+", n) else f'"{n}"' for n in nomes)
    if tipo == "cubicBezier":
        return "cubic-bezier(" + ", ".join(_numero(v) for v in valor) + ")"
    return _numero(valor) if isinstance(valor, (int, float)) else str(valor)


def tokens_css(marca):
    emitidos = [c for c in marca.tokens if not c.startswith("seed.")]
    primitivos = [c for c in emitidos if not marca.e_semantico(c)]
    semanticos = [c for c in emitidos if marca.e_semantico(c)]
    escuros = [c for c in emitidos if marca.tokens[c]["dark"]]

    def linhas(caminhos, recuo, modo="light"):
        saida = []
        for c in caminhos:
            t = marca.tokens[c]
            valor = t["valor"] if modo == "light" else t[modo]
            saida.append(f"{recuo}{nome_css(c)}: {valor_css(marca, t['tipo'], valor)};")
        return saida

    escuro = linhas(escuros, "    ", "dark")
    css = [f"/* {AVISO} */", ":root {", "  color-scheme: light dark;"]
    css += linhas(primitivos, "  ") + ["}", ""]
    # [data-theme] vale em qualquer elemento: um trecho da página pode
    # ficar claro ou escuro independente do tema da raiz.
    css += [':root, [data-theme="light"] {'] + linhas(semanticos, "  ") + ["}", ""]
    css += [':root[data-theme="light"] { color-scheme: light; }', ""]
    # Tema da raiz só em tela: papel é claro mesmo com o sistema em modo escuro.
    css += ["@media screen and (prefers-color-scheme: dark) {", '  :root:not([data-theme="light"]) {']
    css += escuro + ["  }", "}", ""]
    css += ["@media screen {", '  :root[data-theme="dark"] {', "    color-scheme: dark;"]
    css += escuro + ["  }", "}", ""]
    css += [':root [data-theme="dark"] {'] + [l[2:] for l in escuro] + ["}", ""]
    molas = [c for c in emitidos if marca.tokens[c]["mola"]]
    if molas:
        # O cubic-bezier do token só passa do lugar uma vez; linear() traz a
        # mola inteira para quem aceita a função.
        css += ["@supports (transition-timing-function: linear(0, 1)) {", "  :root {"]
        css += [f"    {nome_css(c)}: {mola_linear(c, marca.tokens[c]['mola'])};" for c in molas]
        css += ["  }", "}", ""]
    reduzidos = [c for c in emitidos if marca.tokens[c]["reduced"] is not None]
    if reduzidos:
        # Fica por último: precisa vencer a mola acima.
        css += ["@media (prefers-reduced-motion: reduce) {", "  :root {"]
        css += linhas(reduzidos, "    ", "reduced") + ["  }", "}", ""]
    return "\n".join(css)


def mola_linear(caminho, mola):
    """Resposta ao degrau de uma mola subamortecida, amostrada para linear()."""
    amortecimento = mola.get("amortecimento") if isinstance(mola, dict) else None
    if not isinstance(amortecimento, (int, float)) or not 0 < amortecimento < 1:
        raise ErroDeToken(f"{caminho}: mola.amortecimento precisa ficar entre 0 e 1 (1 não passa do lugar)")
    # A envoltória cai a 0,2% no fim: a mola assenta dentro da duração de
    # quem usa a curva, sem pedir uma duração própria.
    decaimento = 6.2
    frequencia = decaimento / amortecimento * math.sqrt(1 - amortecimento ** 2)
    amostras = 24
    pontos = []
    for i in range(1, amostras):
        t = i / amostras
        x = 1 - math.exp(-decaimento * t) * (math.cos(frequencia * t) + decaimento / frequencia * math.sin(frequencia * t))
        pontos.append(f"{round(x, 3):g}")
    return "linear(" + ", ".join(["0"] + pontos + ["1"]) + ")"


def _primitivas_de_cor(marca):
    return [c for c in marca.tokens if c.startswith("color.") and not marca.e_semantico(c)]


def _papeis_de_cor(marca):
    return [c for c, t in marca.tokens.items()
            if t["tipo"] == "color" and marca.e_semantico(c) and not c.startswith("color.")]


def _classe(prefixo, caminho):
    return f"{prefixo}-{caminho.replace('.', '-')}"


def gerado_css(marca):
    css = [f"/* {AVISO} */",
           "/* Classes de amostra: o manual pinta cada cor sem style inline, o que",
           "   mantém a política de conteúdo sem 'unsafe-inline'. */"]
    for c in _primitivas_de_cor(marca):
        css.append(f".{_classe('sw', c)} {{ background: var({nome_css(c)}); }}")
    for c in _papeis_de_cor(marca):
        css.append(f".{_classe('fg', c)} {{ color: var({nome_css(c)}); }}")
        css.append(f".{_classe('bg', c)} {{ background: var({nome_css(c)}); }}")
    css.append(".tinta-clara { color: var(--color-neutral-0); }")
    css.append(".tinta-escura { color: var(--color-neutral-950); }")
    for tamanho, _, _, _ in marca.escala:
        css.append(f".t-{tamanho} {{ font-size: var(--font-size-{tamanho}); }}")
    # A proporção de cada desenho sai do viewBox: o CSS do manual define só
    # a altura ou a largura e continua valendo quando o desenho muda.
    for nome, (largura, altura, _) in desenhos(marca).items():
        css.append(f".prop-{nome} {{ aspect-ratio: {_numero(largura)} / {_numero(altura)}; }}")
    css.append("/* Coreografia do logo: toca dentro de um elemento com a classe la-tocar. */")
    css += coreografia_css(".la-tocar ", lambda caminho: f"var({nome_css(caminho)})")
    return "\n".join(css) + "\n"


def _virgula(x, casas=2):
    return f"{x:.{casas}f}".replace(".", ",")


def ler_desenho(marca, nome):
    """Devolve (largura, altura, miolo) de manual/assets/<nome>.svg."""
    caminho = marca.manual / "assets" / f"{nome}.svg"
    if not caminho.is_file():
        raise ErroDeToken(f"manual/assets/{nome}.svg não existe: o símbolo e o nome são escritos à mão")
    svg = caminho.read_text(encoding="utf-8")
    m = re.search(r'<svg[^>]*viewBox="0 0 ([\d.]+) ([\d.]+)"[^>]*>(.*)</svg>', svg, re.S)
    if not m:
        raise ErroDeToken(f'assets/{nome}.svg precisa de um <svg> com viewBox="0 0 largura altura"')
    miolo = re.sub(r"<title>.*?</title>", "", m.group(3), flags=re.S).strip()
    return float(m.group(1)), float(m.group(2)), miolo


def mover(miolo, x, y):
    return miolo if (x, y) == (0, 0) else f'<g transform="translate({_numero(x)} {_numero(y)})">{miolo}</g>'


def desenhos(marca):
    """Símbolo e nome como foram escritos, mais os dois logos compostos.
    Os logos só deslocam as duas peças: o traço e as proporções de cada
    uma chegam intactos, e nenhuma delas é redesenhada."""
    ls, hs, simbolo = ler_desenho(marca, "simbolo")
    ln, hn, nome = ler_desenho(marca, "nome")
    pecas = {"simbolo": (ls, hs, simbolo), "nome": (ln, hn, nome)}
    # Logo responsivo: a versão reduzida é opcional e, quando existe,
    # assume os tamanhos pequenos (favicon).
    if (marca.manual / "assets" / f"{REDUZIDO}.svg").is_file():
        pecas[REDUZIDO] = ler_desenho(marca, REDUZIDO)
    logo = marca.config.get("logo", {})
    composicao = logo.get("composicao", COMPOSICOES[0])
    if composicao not in COMPOSICOES:
        raise ErroDeToken(f"$extensions['kit.marca'].logo.composicao precisa ser uma de: {', '.join(COMPOSICOES)}")
    if composicao == "nome":
        # Wordmark puro: o logo é o nome. O símbolo é só a redução dele
        # para os espaços quadrados, e não existe formato vertical.
        return {**pecas, "logo-horizontal": (ln, hn, nome)}
    distancia = logo.get("distancia")
    if not isinstance(distancia, (int, float)) or distancia <= 0:
        raise ErroDeToken("$extensions['kit.marca'].logo.distancia precisa ser a distância entre "
                          "símbolo e nome, em unidades do viewBox")

    altura = max(hs, hn)
    horizontal = mover(simbolo, 0, altura - hs) + mover(nome, ls + distancia, altura - hn)
    largura = max(ls, ln)
    vertical = mover(simbolo, (largura - ls) / 2, 0) + mover(nome, (largura - ln) / 2, hs + distancia)
    return {
        **pecas,
        "logo-horizontal": (ls + distancia + ln, altura, horizontal),
        "logo-vertical": (largura, hs + distancia + hn, vertical),
    }


FORMAS = ("path", "circle", "ellipse", "rect", "line", "polyline", "polygon")


def coreografar(miolo):
    """Marca cada forma do símbolo com o papel dela na animação: a que tem
    traço se desenha (la-traco, com pathLength="1" para o tracejado valer
    em qualquer comprimento), a que só tem preenchimento pousa (la-massa)."""
    if re.search(r"\b(?:class|pathLength)\s*=", miolo):
        raise ErroDeToken("assets/simbolo.svg não pode trazer class nem pathLength: "
                          "o gerador escreve os dois na versão animada")
    papeis = []

    def andar(no, stroke):
        stroke = no.get("stroke", stroke)
        if no.tag.rsplit("}", 1)[-1] in FORMAS:
            papeis.append("la-massa" if stroke in (None, "none") else "la-traco")
        for filho in no:
            andar(filho, stroke)

    andar(ElementTree.fromstring(f"<svg>{miolo}</svg>"), None)
    fila = iter(papeis)

    def marcar(m):
        papel = next(fila)
        return f'<{m.group(1)} class="{papel}"' + (' pathLength="1"' if papel == "la-traco" else "")

    return re.sub(rf"<({'|'.join(FORMAS)})\b", marcar, miolo)


def logo_coreografado(marca):
    """O logo horizontal com o símbolo marcado e o nome num grupo próprio.
    O grupo fica dentro do deslocamento: transform animado por CSS
    substituiria o atributo transform do mesmo elemento."""
    todos = desenhos(marca)
    ls, hs, simbolo = todos["simbolo"]
    ln, hn, nome = todos["nome"]
    largura, altura, _ = todos["logo-horizontal"]
    if marca.config.get("logo", {}).get("composicao") == "nome":
        # Wordmark puro: o logo é só o nome, que chega sozinho.
        return largura, altura, f'<g class="la-nome">{nome}</g>'
    miolo = (mover(coreografar(simbolo), 0, altura - hs)
             + mover(f'<g class="la-nome">{nome}</g>', largura - ln, altura - hn))
    return largura, altura, miolo


def coreografia_css(prefixo, valor):
    """As regras da animação do logo. `valor` devolve o token como variável
    (manual) ou já resolvido (SVG avulso, que não enxerga tokens.css).
    Cada quadro-chave só descreve a partida: a chegada é o desenho como
    está no arquivo, e sem animação nada muda."""
    alvos = [f"{prefixo}.la-traco", f"{prefixo}.la-massa", f"{prefixo}.la-nome"]
    return [
        f"{alvos[0]} {{ animation: la-desenhar {valor('motion.logo.draw')} {valor('easing.standard')} backwards; }}",
        f"{alvos[1]} {{ animation: la-pousar {valor('motion.logo.land')} {valor('easing.spring')} "
        f"{valor('motion.logo.land-delay')} backwards; }}",
        f"{alvos[2]} {{ animation: la-chegar {valor('motion.logo.name')} {valor('easing.enter')} "
        f"{valor('motion.logo.name-delay')} backwards; }}",
        ".la-massa, .la-nome { transform-box: fill-box; transform-origin: center; }",
        # O intervalo maior que o traço e a partida além dele evitam o ponto
        # que a ponta redonda deixaria no começo do caminho ainda vazio.
        "@keyframes la-desenhar { from { stroke-dasharray: 1 1.1; stroke-dashoffset: 1.05; } "
        "to { stroke-dasharray: 1 1.1; stroke-dashoffset: 0; } }",
        "@keyframes la-pousar { from { opacity: 0; transform: scale(0); } }",
        "@keyframes la-chegar { from { opacity: 0; transform: translateX(-8%); } }",
        f"@media (prefers-reduced-motion: reduce) {{ {', '.join(alvos)} {{ animation: none; }} }}",
    ]


def _ms(marca, caminho):
    _, valor = marca.resolver(caminho)
    if not isinstance(valor, dict) or valor.get("unit") not in ("ms", "s"):
        raise ErroDeToken(f"{caminho} precisa ser uma duração em ms ou s")
    return valor["value"] * (1000 if valor["unit"] == "s" else 1)


def fim_da_abertura(marca):
    """Milissegundos até o último passo do logo de abertura terminar."""
    return max(_ms(marca, "motion.logo.draw"),
               _ms(marca, "motion.logo.land-delay") + _ms(marca, "motion.logo.land"),
               _ms(marca, "motion.logo.name-delay") + _ms(marca, "motion.logo.name"))


def logo_animado_svg(marca):
    """Logo de abertura num arquivo só, para splash de app e de site: toca
    uma vez ao carregar e para no logo oficial."""
    limite = marca.config.get("logo", {}).get("abertura_max_ms", 1200)
    if fim_da_abertura(marca) > limite:
        raise ErroDeToken(f"o logo de abertura termina em {fim_da_abertura(marca):g} ms, acima de "
                          f"logo.abertura_max_ms ({limite:g}): encurte motion.logo.*")
    # Um passo por vez: o ponto pousa na ponta do traço já desenhado e o
    # nome só chega com o ponto no lugar. Sobreposição maior embola tudo.
    traco, pouso = _ms(marca, "motion.logo.draw"), _ms(marca, "motion.logo.land-delay")
    if pouso < traco - 80:
        raise ErroDeToken(f"motion.logo.land-delay ({pouso:g} ms) começa antes de o traço terminar "
                          f"({traco:g} ms): use ao menos {traco - 80:g} ms")
    nome, meio_pouso = _ms(marca, "motion.logo.name-delay"), pouso + _ms(marca, "motion.logo.land") / 2
    if nome < meio_pouso:
        raise ErroDeToken(f"motion.logo.name-delay ({nome:g} ms) começa antes de o ponto pousar "
                          f"({meio_pouso:g} ms): use ao menos {meio_pouso:g} ms")

    def literal(caminho):
        final, valor = marca.resolver(caminho)
        return valor_css(marca, marca.tokens[final]["tipo"], valor)

    claro, escuro = marca.hex("logo.color", "light"), marca.hex("logo.color", "dark")
    regras = [f"svg {{ color: {claro}; }}", f"@media (prefers-color-scheme: dark) {{ svg {{ color: {escuro}; }} }}"]
    regras += coreografia_css("", literal)
    mola = marca.tokens["easing.spring"]["mola"]
    if mola:
        regras.insert(-1, "@supports (animation-timing-function: linear(0, 1)) { .la-massa { "
                          f"animation-timing-function: {mola_linear('easing.spring', mola)}; }} }}")
    return _svg(marca, logo_coreografado(marca), "<style>" + " ".join(regras) + "</style>")


def bloco_simbolo(marca):
    simbolos = "".join(
        f'<symbol id="{nome}" viewBox="0 0 {_numero(largura)} {_numero(altura)}">{miolo}</symbol>'
        for nome, (largura, altura, miolo) in desenhos(marca).items())
    return f'<svg class="sprite" width="0" height="0" aria-hidden="true" focusable="false">{simbolos}</svg>'


def _svg(marca, desenho, miolo_extra=""):
    largura, altura, miolo = desenho
    titulo = html.escape(str(marca.config.get("nome", "")))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {_numero(largura)} {_numero(altura)}">'
            f"<title>{titulo}</title>{miolo_extra}{miolo}</svg>\n")


def favicon_svg(marca):
    token = marca.config.get("favicon", "logo.color")
    claro, escuro = marca.hex(token, "light"), marca.hex(token, "dark")
    # Um SVG avulso não enxerga tokens.css: as cores entram resolvidas aqui.
    estilo = f"<style>svg{{color:{claro}}}@media (prefers-color-scheme:dark){{svg{{color:{escuro}}}}}</style>"
    pecas = desenhos(marca)
    return _svg(marca, pecas.get(REDUZIDO, pecas["simbolo"]), estilo)


def arquivos_de_logo(marca):
    """Logos compostos (herdam a cor de quem usa) e as versões de cor fixa,
    para os lugares onde o SVG entra como imagem e currentColor vira preto."""
    # Preto e branco puros são as versões de uma cor: impressão de 1 bit
    # não tem passo de rampa.
    versoes = {"cor": marca.hex("logo.color"), "preto": "#000000", "branco": "#ffffff"}
    arquivos = {}
    for nome, desenho in desenhos(marca).items():
        if nome.startswith("logo-"):
            arquivos[marca.manual / "assets" / f"{nome}.svg"] = _svg(marca, desenho)
        if nome != "nome":
            for versao, hexa in versoes.items():
                arquivos[marca.manual / "downloads" / f"{nome}-{versao}.svg"] = \
                    _svg(marca, desenho).replace("currentColor", hexa)
    return arquivos


INDICE = (
    ("Início", ("regras",)),
    ("Logo", ("logo", "construcao", "protecao", "versoes", "incorretos")),
    ("Sistema", ("paleta", "contraste", "tipografia", "componentes", "movimento")),
    ("Entrega", ("aplicacoes", "tokens", "arquivos")),
)
NOMES_DE_DESENHO = {"logo-horizontal": "Horizontal", "logo-vertical": "Vertical", "simbolo": "Símbolo",
                    "simbolo-reduzido": "Símbolo reduzido"}
ERROS = ("distorcer", "girar", "contraste", "efeito", "cor", "aproximar")


def conteudo(marca):
    """conteudo.json, lido uma vez por marca."""
    if not hasattr(marca, "conteudo"):
        caminho = marca.raiz / "conteudo.json"
        try:
            marca.conteudo = json.loads(caminho.read_text(encoding="utf-8"))
        except OSError as erro:
            raise ErroDeToken(f"não consegui ler {caminho}: {erro.strerror}") from None
        except ValueError as erro:
            raise ErroDeToken(f"{caminho} não é JSON válido: {erro}") from None
    return marca.conteudo


def texto(marca, caminho):
    """O texto em conteudo.json no caminho com pontos, escapado; **x** vira <b>."""
    no = conteudo(marca)
    for parte in caminho.split("."):
        try:
            no = no[int(parte)] if isinstance(no, list) else no[parte]
        except (KeyError, IndexError, ValueError):
            raise ErroDeToken(f"conteudo.json não tem {caminho}") from None
    if not isinstance(no, str):
        raise ErroDeToken(f"conteudo.json: {caminho} precisa ser texto")
    return re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", html.escape(no, quote=False))


def _nome(marca):
    return html.escape(str(marca.config.get("nome", "")))


def _versao(marca):
    return html.escape(str(marca.config.get("versao", "0.0.0")))


def _icone(nome):
    return f'<svg class="ic" aria-hidden="true"><use href="#i-{nome}"/></svg>'


def _uso(desenho, classe="", rotulo=""):
    papel = f'role="img" aria-label="{html.escape(rotulo)}"' if rotulo else 'aria-hidden="true"'
    classes = f"prop-{desenho} {classe}".strip()
    return f'<svg class="{classes}" {papel}><use href="#{desenho}"/></svg>'


def bloco_meta(marca):
    return (f"<title>{_nome(marca)}: manual de marca</title>\n"
            f'<meta name="application-name" content="{_nome(marca)}">')


def bloco_indice(marca):
    secoes = conteudo(marca).get("secoes", {})
    partes = ['<nav class="indice" aria-label="Seções do manual"><div class="indice__grupos">']
    for grupo, ids in INDICE:
        links = "".join(f'<a href="#{i}">{texto(marca, f"secoes.{i}.rotulo")}</a>' for i in ids if i in secoes)
        partes.append(f'<div class="indice__grupo"><p class="rot">{grupo}</p>{links}</div>')
    partes.append("</div></nav>")
    return "\n".join(partes)


def bloco_cabeca(marca, secao):
    return (f'<div class="cabeca">\n<div>\n<p class="rot" data-embaralha>{texto(marca, f"secoes.{secao}.rotulo")}</p>\n'
            f'<h2 class="titulo split" id="h-{secao}"><a class="ancora" href="#{secao}" data-copia-link>'
            f'{texto(marca, f"secoes.{secao}.titulo")}{_icone("link")}</a></h2>\n</div>\n'
            f'<p class="lede" data-a>{texto(marca, f"secoes.{secao}.lead")}</p>\n</div>')


def bloco_capa_titulo(marca):
    # Cada palavra no seu recorte, já na página: a abertura é só CSS e
    # começa na primeira pintura. A última fica na cor de acento.
    palavras = texto(marca, "capa.titulo").split()
    return " ".join([f'<span class="w"><span class="wi">{p}</span></span>' for p in palavras[:-1]]
                    + [f'<span class="w"><em class="wi">{palavras[-1]}</em></span>'])


def bloco_capa_meta(marca):
    dados = (("Marca", _nome(marca)), ("Para", texto(marca, "para")), ("Versão", _versao(marca)),
             ("Data", texto(marca, "data")))
    return "\n".join(f'<div><dt class="rot">{rotulo}</dt><dd>{valor}</dd></div>' for rotulo, valor in dados)


def bloco_capa_simbolo(marca):
    largura, altura, miolo = desenhos(marca)["simbolo"]
    return (f'<svg class="capa__simbolo cor-logo" viewBox="0 0 {_numero(largura)} {_numero(altura)}" '
            f'role="img" aria-label="Símbolo {_nome(marca)}">{coreografar(miolo)}</svg>')


def bloco_regras(marca):
    itens = []
    for i, regra in enumerate(conteudo(marca).get("regras", [])):
        itens.append(f'<li class="regra" data-a><span class="regra__n">{i + 1:02d}</span>'
                     f'<h3>{texto(marca, f"regras.{i}.titulo")}</h3><p>{texto(marca, f"regras.{i}.texto")}</p></li>')
    return '<ol class="regras">\n' + "\n".join(itens) + "\n</ol>"


def bloco_vitrines(marca):
    existentes = desenhos(marca)
    cartoes = []
    for desenho, rotulo in NOMES_DE_DESENHO.items():
        if desenho not in existentes or desenho not in conteudo(marca).get("logo", {}):
            continue
        cartoes.append(
            f'<figure class="vitrine vitrine--{desenho}" data-a>'
            f'<div class="vitrine__palco">{_uso(desenho, "cor-logo", f"{rotulo}, {marca.config.get('nome', '')}")}</div>'
            f'<figcaption><span class="rot">{rotulo}</span>{texto(marca, f"logo.{desenho}")}</figcaption>'
            f'<a class="baixar" href="downloads/{desenho}-cor.svg" download>{_icone("baixar")}Baixar</a></figure>')
    return '<div class="vitrines">\n' + "\n".join(cartoes) + "\n</div>"


def _construcao(marca):
    return marca.config.get("logo", {}).get("construcao", {})


def bloco_construcao(marca):
    """O símbolo sobre a grade de X: a grade, a caixa e as cotas entram
    depois do desenho."""
    largura, altura, miolo = desenhos(marca)["simbolo"]
    x = _construcao(marca).get("x")
    if not isinstance(x, (int, float)) or x <= 0:
        raise ErroDeToken("$extensions['kit.marca'].logo.construcao.x precisa ser o valor de X no viewBox")
    m = x * 1.6
    grade = []
    passo = x / 2
    for i in range(int(largura / passo) + 1):
        grade.append(f'<line x1="{_numero(i * passo)}" y1="0" x2="{_numero(i * passo)}" y2="{_numero(altura)}"/>')
    for i in range(int(altura / passo) + 1):
        grade.append(f'<line x1="0" y1="{_numero(i * passo)}" x2="{_numero(largura)}" y2="{_numero(i * passo)}"/>')
    em_x = lambda medida: _virgula(medida / x, 1).removesuffix(",0") + "X"
    fonte = _numero(round(x * 0.42, 3))
    cotas = (f'<g class="cota" font-size="{fonte}">'
             f'<line x1="0" y1="{_numero(-m / 2)}" x2="{_numero(largura)}" y2="{_numero(-m / 2)}"/>'
             f'<text x="{_numero(largura / 2)}" y="{_numero(-m / 2 - x * 0.25)}" text-anchor="middle">{em_x(largura)}</text>'
             f'<line x1="{_numero(-m / 2)}" y1="0" x2="{_numero(-m / 2)}" y2="{_numero(altura)}"/>'
             f'<text x="{_numero(-m / 2 - x * 0.25)}" y="{_numero(altura / 2)}" text-anchor="middle" '
             f'transform="rotate(-90 {_numero(-m / 2 - x * 0.25)} {_numero(altura / 2)})">{em_x(altura)}</text>'
             f'<rect class="unidade" x="{_numero(largura + m * 0.35)}" y="0" width="{_numero(x)}" height="{_numero(x)}"/>'
             f'<text x="{_numero(largura + m * 0.35 + x / 2)}" y="{_numero(x * 1.75)}" text-anchor="middle">X</text></g>')
    caixa = f"{_numero(-m)} {_numero(-m)} {_numero(largura + m * 2)} {_numero(altura + m * 2)}"
    notas = "".join(f"<li data-a>{texto(marca, f'construcao.{i}')}</li>"
                    for i in range(len(conteudo(marca).get("construcao", []))))
    return (f'<div class="construcao">\n<figure class="construcao__arte" data-a>'
            f'<svg viewBox="{caixa}" role="img" aria-label="Construção do símbolo sobre a grade de X">'
            f'<g class="guias"><g class="grade">{"".join(grade)}</g>'
            f'<rect class="caixa" x="0" y="0" width="{_numero(largura)}" height="{_numero(altura)}"/>{cotas}</g>'
            f'<g class="desenha cor-logo">{coreografar(miolo)}</g></svg></figure>\n'
            f'<ol class="notas">{notas}</ol>\n</div>')


def bloco_protecao(marca):
    largura, altura, _ = desenhos(marca)["logo-horizontal"]
    margem = marca.config.get("logo", {}).get("distancia", altura / 4)
    caixa = f"{_numero(-margem)} {_numero(-margem)} {_numero(largura + 2 * margem)} {_numero(altura + 2 * margem)}"
    zona = (f'<path class="zona" fill-rule="evenodd" d="M{_numero(-margem)} {_numero(-margem)}h{_numero(largura + 2 * margem)}'
            f'v{_numero(altura + 2 * margem)}h{_numero(-largura - 2 * margem)}z M0 0v{_numero(altura)}h{_numero(largura)}'
            f'v{_numero(-altura)}z"/>')
    tamanhos = "".join(
        f'<li><span class="minimo minimo--{px}">{_uso("simbolo", "cor-logo")}</span><span class="rot">{px} px</span></li>'
        for px in (16, 24, 32, 48))
    return (f'<div class="protecao">\n<figure class="protecao__arte" data-a>'
            f'<svg viewBox="{caixa}" role="img" aria-label="Área de proteção do logo">{zona}'
            f'<rect class="limite" x="{_numero(-margem)}" y="{_numero(-margem)}" width="{_numero(largura + 2 * margem)}" '
            f'height="{_numero(altura + 2 * margem)}"/><use class="cor-logo" href="#logo-horizontal" '
            f'width="{_numero(largura)}" height="{_numero(altura)}"/></svg>'
            f'<figcaption>{texto(marca, "protecao.faixa")}</figcaption></figure>\n'
            f'<figure class="protecao__minimo" data-a><ol class="tamanhos">{tamanhos}</ol>'
            f'<figcaption>{texto(marca, "protecao.minimo")}</figcaption></figure>\n</div>')


def bloco_versoes(marca):
    estilos = ("principal", "escuro", "negativa", "mono")
    cartoes = []
    for i, estilo in enumerate(estilos[:len(conteudo(marca).get("versoes", []))]):
        tema = ' data-theme="dark"' if estilo == "escuro" else ""
        cartoes.append(f'<figure class="versao versao--{estilo}" data-a><div class="versao__palco"{tema}>'
                       f'{_uso("logo-horizontal")}</div><figcaption>{texto(marca, f"versoes.{i}")}</figcaption></figure>')
    return '<div class="versoes">\n' + "\n".join(cartoes) + "\n</div>"


def bloco_incorretos(marca):
    todos = desenhos(marca)
    cartoes = []
    for i, item in enumerate(conteudo(marca).get("incorretos", [])):
        erro = item.get("erro")
        if erro not in ERROS:
            raise ErroDeToken(f"conteudo.json: incorretos[{i}].erro precisa ser um de: {', '.join(ERROS)}")
        if erro == "aproximar":
            if "logo-vertical" not in todos:
                continue
            ls, hs, simbolo = todos["simbolo"]
            ln, hn, nome = todos["nome"]
            altura = max(hs, hn)
            distancia = 0
            miolo = mover(simbolo, 0, altura - hs) + mover(nome, ls + distancia, altura - hn)
            arte = (f'<svg class="cor-logo" viewBox="0 0 {_numero(ls + distancia + ln)} {_numero(altura)}" '
                    f'aria-hidden="true">{miolo}</svg>')
        else:
            arte = _uso("logo-horizontal", "cor-logo")
        cartoes.append(f'<figure class="erro erro--{erro}" data-a><div class="erro__palco">{arte}</div>'
                       f'<figcaption>{_icone("x")}{texto(marca, f"incorretos.{i}.texto")}</figcaption></figure>')
    return '<div class="erros">\n' + "\n".join(cartoes) + "\n</div>"


def _tinta(marca, hexa):
    branco, preto = marca.hex("color.neutral.0"), marca.hex("color.neutral.950")
    return "tinta-escura" if cor.contraste(hexa, preto) >= cor.contraste(hexa, branco) else "tinta-clara"


def bloco_paleta(marca):
    cartoes = []
    for i, item in enumerate(conteudo(marca).get("paleta", [])):
        final, valor = marca.resolver(item["papel"])
        hexa = valor["hex"]
        L, C, H = valor["components"]
        cartoes.append(
            f'<div class="cor" data-a><button class="cor__amostra {_classe("sw", final)} {_tinta(marca, hexa)}" '
            f'type="button" data-copiar="{hexa}" aria-label="Copiar {hexa}"><span class="rot">'
            f'{final.removeprefix("color.")}</span><span class="dica-copiar">{_icone("copiar")}Copiar</span></button>'
            f'<div class="cor__dados"><h3>{texto(marca, f"paleta.{i}.nome")}</h3><p>{texto(marca, f"paleta.{i}.uso")}</p>'
            f'<p class="hex">{hexa.upper()}<span>oklch({L:.3f} {C:.3f} {H:.0f})</span></p>'
            f'<code>{nome_css(item["papel"])}</code></div></div>')
    rampas = []
    for familia, info in marca.familias.items():
        amostras = []
        for c in _primitivas_de_cor(marca):
            if c.split(".")[1] != familia:
                continue
            hexa = marca.tokens[c]["valor"]["hex"]
            passo = c.split(".")[2]
            amostras.append(f'<button class="passo {_classe("sw", c)} {_tinta(marca, hexa)}" type="button" '
                            f'data-copiar="{hexa}" aria-label="Copiar {familia} {passo}, {hexa}">'
                            f'<b>{passo}</b><span>{hexa.upper()}</span></button>')
        rampas.append(f'<div class="rampa" data-a><p class="rot">{familia} <span>matiz {info["matiz"]:.0f}°</span></p>'
                      f'<div class="rampa__passos">{"".join(amostras)}</div></div>')
    return (f'<div class="cores">\n' + "\n".join(cartoes) + '\n</div>\n<div class="rampas">\n'
            + "\n".join(rampas) + "\n</div>")


def bloco_contraste(marca):
    grupos = {}
    for linha in marca.medir_contraste():
        grupos.setdefault((linha["uso"], linha["fg"]), []).append(linha)
    cartoes = []
    for (uso, fg), linhas in grupos.items():
        primeira = linhas[0]
        passa = all(l[modo] >= l["min"] for l in linhas for modo in ("light", "dark"))
        pior = min(min(l["light"], l["dark"]) for l in linhas)
        nivel = "texto" if primeira["min"] >= 4.5 else "gráfico"
        fundos = ", ".join(l["bg"] for l in linhas)
        cartoes.append(
            f'<figure class="par" data-a><div class="par__amostra {_classe("fg", fg)} {_classe("bg", primeira["bg"])}">'
            f'<span class="par__aa">Aa</span><span class="par__razao"><span class="no-claro">'
            f'{_virgula(primeira["light"], 1)}</span><span class="no-escuro">{_virgula(primeira["dark"], 1)}</span>'
            f'<small>:1</small></span></div><figcaption><b>{html.escape(uso)}</b>'
            f'<span><code>{fg}</code> sobre <code>{fundos}</code></span>'
            f'<span class="par__veredito par__veredito--{"passa" if passa else "falha"}">'
            f'{"Passa" if passa else "Falha"} {_virgula(primeira["min"], 1).removesuffix(",0")}:1 {nivel}</span>'
            f'<span class="par__pior"><span class="no-claro">escuro {_virgula(primeira["dark"], 1)}:1</span>'
            f'<span class="no-escuro">claro {_virgula(primeira["light"], 1)}:1</span>, pior caso {_virgula(pior, 1)}:1</span>'
            f'</figcaption></figure>')
    return '<div class="pares">\n' + "\n".join(cartoes) + "\n</div>"


def bloco_escala(marca):
    linhas = []
    for tamanho, px, _, uso in reversed(marca.escala):
        titulo = " titulo-fonte" if tamanho in ("xl", "2xl", "3xl") else ""
        linhas.append(f'<li data-a><span class="escala__dado"><code>--font-size-{tamanho}</code>{px} px</span>'
                      f'<span class="t-{tamanho}{titulo}">{html.escape(uso)}</span></li>')
    return '<ol class="escala">\n' + "\n".join(linhas) + "\n</ol>"


def _pilha(marca, caminho):
    valor = marca.resolver(caminho)[1]
    return html.escape(", ".join(valor[:3] if isinstance(valor, list) else [valor]))


def bloco_familias(marca):
    return (f'<p class="rot">Título</p><p class="familia__pilha">{_pilha(marca, "font.family.display")}</p>'
            f'<p class="rot">Texto</p><p class="familia__pilha">{_pilha(marca, "font.family.body")}</p>')


def _curva(valor):
    x1, y1, x2, y2 = valor
    return (f'<svg class="curva" viewBox="-0.1 -0.5 1.2 2" aria-hidden="true"><path class="curva__eixo" d="M0 1H1M0 0H1"/>'
            f'<path d="M0 1C{_numero(x1)} {_numero(round(1 - y1, 3))} {_numero(x2)} {_numero(round(1 - y2, 3))} 1 0"/></svg>')


def bloco_movimento(marca):
    itens = []
    for c, t in marca.tokens.items():
        if c.split(".")[0] not in ("duration", "easing"):
            continue
        arte = _curva(t["valor"]) if t["tipo"] == "cubicBezier" else ""
        valor = "" if t["tipo"] == "cubicBezier" else f'<b>{valor_css(marca, t["tipo"], t["valor"])}</b>'
        itens.append(f'<li data-a>{arte}<code>{nome_css(c)}</code>{valor}<span>{html.escape(t["descricao"])}</span></li>')
    return '<ul class="tempos">\n' + "\n".join(itens) + "\n</ul>"


def bloco_logo_animado(marca):
    largura, altura, miolo = logo_coreografado(marca)
    return (f'<svg class="la prop-logo-horizontal" viewBox="0 0 {_numero(largura)} {_numero(altura)}" '
            f'role="img" aria-label="Logo {_nome(marca)}">{miolo}</svg>')


def bloco_tela(marca):
    tela = conteudo(marca).get("aplicacoes", {}).get("tela", {})
    linhas = []
    for i, item in enumerate(tela.get("itens", [])):
        estado = item.get("estado")
        if estado not in ("success", "warning", "danger", "info"):
            raise ErroDeToken(f"conteudo.json: aplicacoes.tela.itens[{i}].estado precisa ser success, warning, "
                              "danger ou info")
        base = f"aplicacoes.tela.itens.{i}"
        linhas.append(f'<li><span class="tela__sala"><b>{texto(marca, base + ".nome")}</b>'
                      f'<small>{texto(marca, base + ".detalhe")}</small></span>'
                      f'<span class="selo selo--{estado}">{texto(marca, base + ".rotulo")}</span></li>')
    menu = tela.get("menu", [])
    if not menu:
        raise ErroDeToken("conteudo.json: aplicacoes.tela.menu precisa de ao menos um item")
    itens = "".join(f'<span class="tela__item{" tela__item--ativo" if i == 0 else ""}">'
                    f'{texto(marca, f"aplicacoes.tela.menu.{i}")}</span>' for i in range(len(menu)))
    return (f'<div class="tela__lado">{_uso("logo-horizontal", "cor-logo tela__logo")}{itens}'
            f'</div><div class="tela__corpo"><div class="tela__topo">'
            f'<h3>{texto(marca, "aplicacoes.tela.titulo")}</h3><span class="botao botao--acao">'
            f'{texto(marca, "componentes.acao")}</span></div><ul class="tela__lista">{"".join(linhas)}</ul></div>')


def bloco_aba(marca):
    return (f'<img src="assets/favicon.svg" alt="" width="16" height="16"><span class="aba__titulo">'
            f'{texto(marca, "aplicacoes.tela.titulo")} · {_nome(marca)}</span>')


def bloco_tokens_css(marca):
    return html.escape(tokens_css(marca), quote=False)


def bloco_tokens_json(marca):
    return html.escape(json.dumps(marca.arvore, ensure_ascii=False, indent=2), quote=False)


def _arquivos(marca):
    """(rótulo, caminho relativo a manual/, bytes) de cada arquivo para baixar."""
    lista = []
    for caminho, conteudo_ in arquivos_de_logo(marca).items():
        if caminho.parent.name == "downloads":
            desenho, versao = caminho.stem.rsplit("-", 1)
            rotulo = NOMES_DE_DESENHO.get(desenho, desenho.replace("-", " ").capitalize())
            rotulo = f"Logo {rotulo.lower()}" if desenho.startswith("logo-") else rotulo
            lista.append((f"{rotulo}, {versao}", f"downloads/{caminho.name}", conteudo_))
    lista.append(("Logo animado", "downloads/logo-animado.svg", logo_animado_svg(marca)))
    lista.append(("Favicon", "assets/favicon.svg", favicon_svg(marca)))
    lista.append(("Tokens, CSS", "tokens.css", tokens_css(marca)))
    lista.append(("Tokens, JSON", "downloads/tokens.json", json.dumps(marca.arvore, ensure_ascii=False, indent=2) + "\n"))
    return [(rotulo, caminho, len(texto_.encode("utf-8"))) for rotulo, caminho, texto_ in lista]


def bloco_arquivos(marca):
    itens = []
    for rotulo, caminho, tamanho in _arquivos(marca):
        tipo = caminho.rsplit(".", 1)[-1].upper()
        itens.append(f'<li data-a><a href="{caminho}" download>{_icone("baixar")}<span>{html.escape(rotulo)}</span>'
                     f'<small>{tipo}, {_virgula(tamanho / 1024, 1)} KB</small></a></li>')
    return '<ul class="arquivos">\n' + "\n".join(itens) + "\n</ul>"


def bloco_rodape(marca):
    return f"Manual de marca {_nome(marca)}, versão {_versao(marca)}, {texto(marca, 'data')}"


def bloco_simbolo(marca):
    simbolos = "".join(
        f'<symbol id="{nome}" viewBox="0 0 {_numero(largura)} {_numero(altura)}">{miolo}</symbol>'
        for nome, (largura, altura, miolo) in desenhos(marca).items())
    return f'<svg class="sprite" width="0" height="0" aria-hidden="true" focusable="false">{simbolos}</svg>'


BLOCOS = {
    "meta": bloco_meta,
    "simbolo": bloco_simbolo,
    "versao": _versao,
    "indice": bloco_indice,
    "capa-titulo": bloco_capa_titulo,
    "capa-simbolo": bloco_capa_simbolo,
    "capa-meta": bloco_capa_meta,
    "regras": bloco_regras,
    "vitrines": bloco_vitrines,
    "construcao": bloco_construcao,
    "protecao": bloco_protecao,
    "versoes": bloco_versoes,
    "incorretos": bloco_incorretos,
    "paleta": bloco_paleta,
    "contraste": bloco_contraste,
    "familias": bloco_familias,
    "escala": bloco_escala,
    "movimento": bloco_movimento,
    "logo-animado": bloco_logo_animado,
    "tela": bloco_tela,
    "aba": bloco_aba,
    "tokens-css": bloco_tokens_css,
    "tokens-json": bloco_tokens_json,
    "arquivos": bloco_arquivos,
    "rodape": bloco_rodape,
}
MARCADOR = re.compile(r"(<!-- gerado:([\w.-]+) -->).*?(<!-- /gerado:\2 -->)", re.S)


def preencher_blocos(marca, pagina):
    """Escreve cada bloco marcado: os de BLOCOS, cabeca-<seção> com o
    cabeçalho da seção e texto-<caminho> com um texto de conteudo.json."""
    def escrever(m):
        nome = m.group(2)
        if nome in BLOCOS:
            saida = BLOCOS[nome](marca)
        elif nome.startswith("cabeca-"):
            saida = bloco_cabeca(marca, nome.removeprefix("cabeca-"))
        elif nome.startswith("texto-"):
            saida = texto(marca, nome.removeprefix("texto-"))
        else:
            raise ErroDeToken(f"index.html tem o bloco desconhecido <!-- gerado:{nome} -->")
        quebra = "\n" if "\n" in saida else ""
        return f"{m.group(1)}{quebra}{saida}{quebra}{m.group(3)}"

    return MARCADOR.sub(escrever, pagina)


def saidas(marca):
    """Conteúdo de cada arquivo gerado. verificar.py compara com o disco."""
    manual = marca.manual
    indice = manual / "index.html"
    return {
        manual / "tokens.css": tokens_css(marca),
        manual / "gerado.css": gerado_css(marca),
        manual / "downloads" / "tokens.json": json.dumps(marca.arvore, ensure_ascii=False, indent=2) + "\n",
        manual / "assets" / "favicon.svg": favicon_svg(marca),
        **arquivos_de_logo(marca),
        manual / "downloads" / "logo-animado.svg": logo_animado_svg(marca),
        indice: preencher_blocos(marca, indice.read_text(encoding="utf-8")),
    }


def main(argv=("gerar.py",)):
    try:
        marca = Marca()
        arquivos = saidas(marca)
    except (ErroDeToken, OSError) as erro:
        print(f"erro: {erro}", file=sys.stderr)
        return 2
    for caminho, conteudo in arquivos.items():
        caminho.parent.mkdir(parents=True, exist_ok=True)
        caminho.write_text(conteudo, encoding="utf-8")
        print(f"gerado  {caminho.relative_to(marca.raiz)}")
    print(f"paleta  {marca.estrategia}, {len(marca.sementes)} semente(s)")
    for familia, info in marca.familias.items():
        ancora = f", âncora {info['ancora']}, ação {info['acao']}" if info["ancora"] else ""
        print(f"rampa   {familia:<8} matiz {info['matiz']:6.1f}{ancora}  ({info['origem']})")
    for aviso in marca.avisos:
        print(f"aviso: {aviso}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

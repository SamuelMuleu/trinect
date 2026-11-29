"""Lê tokens.json (DTCG), deriva as rampas de cor e resolve referências."""
import copy
import json
import re
from pathlib import Path

import cor

# A pasta que contém scripts/: a marca é a cópia de modelo/ no projeto.
KIT = Path(__file__).resolve().parent.parent
EXT = "kit.marca"

PASSOS = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950]
L_ALVO = {50: 0.975, 100: 0.94, 200: 0.88, 300: 0.80, 400: 0.70, 500: 0.60,
          600: 0.51, 700: 0.43, 800: 0.35, 900: 0.27, 950: 0.20}
# O croma cai nas pontas: perto do branco e do preto o sRGB não comporta
# cor saturada, e forçar ali desloca a matiz percebida.
FATOR_CROMA = {50: 0.10, 100: 0.22, 200: 0.42, 300: 0.68, 400: 0.88, 500: 1.0,
               600: 1.0, 700: 0.92, 800: 0.78, 900: 0.62, 950: 0.45}
ANCORAS = [300, 400, 500, 600, 700]
SEPARACAO_MINIMA = 30
# Abaixo deste croma a semente é cinza: a matiz calculada é ruído e não
# pode tingir os neutros nem empurrar as cores de estado.
CROMA_ACROMATICO = 0.02
ESTADOS = {"chroma": 0.14,
           "hues": {"success": 150, "warning": 80, "danger": 27, "info": 245}}
CONTRASTE_DE_ROTULO = 4.5
CONTRASTE_DE_CONTROLE = 3
TINTAS = ("0", "950")
# O fundo claro mais escuro em que um controle aparece: quem alcança 3:1
# contra ele alcança contra a página e contra a superfície.
FUNDO_CLARO_LIMITE = "100"
ALIAS = re.compile(r"^\{([^{}]+)\}$")

# Estratégia de paleta: quantas sementes e a distância de matiz de cada
# uma até seed.brand, em graus. None deixa o lado aberto.
ESTRATEGIAS = {
    "monocromatica": {"sementes": (1, 1)},
    "duas-sementes": {"sementes": (2, 2), "distancia": (60, None)},
    "analoga": {"sementes": (2, 3), "distancia": (20, 60)},
    "complementar": {"sementes": (2, 2), "distancia": (150, None)},
    "neutra-com-acento": {"sementes": (1, 1)},
    "alto-contraste": {"sementes": (1, 2)},
}
# Em alto-contraste o par de texto sobe de AA para AAA e o de controle,
# de 3:1 para o que era exigido de texto.
PISOS_DE_ALTO_CONTRASTE = ((4.5, 7), (0, 4.5))

TAMANHOS = ["xs", "sm", "md", "lg", "xl", "2xl", "3xl"]
# Abaixo da base a escala não segue a razão: legenda e rótulo precisam
# continuar legíveis, e a razão levaria os dois para menos de 12 px.
PISO_DE_FONTE = 12
BASE_DE_FONTE = (16, 20)
RAZAO_DE_ESCALA = (1.125, 1.618)
SALTO_MINIMO = 1.12
PASSOS_DE_ESCALA = {"lg": 1, "xl": 2, "2xl": 3, "3xl": 4}


class ErroDeToken(Exception):
    pass


def _token_cor(L, C, H):
    L, C, H = cor.encaixar_no_srgb(L, C, H)
    return {"$value": {"colorSpace": "oklch",
                       "components": [round(L, 4), round(C, 4), round(H, 2)],
                       "hex": cor.oklch_para_hex(L, C, H)}}


def ler_cor(valor, onde):
    """Devolve ((L, C, H), hex). Com `hex` e `components` juntos, o hex é a
    cor e os componentes precisam descrever a mesma: quem troca só um dos
    dois fica com uma semente que diz duas cores."""
    if not isinstance(valor, dict):
        raise ErroDeToken(f"{onde}: cor precisa de 'hex' ou de colorSpace oklch/srgb com components")
    espaco, componentes = valor.get("colorSpace"), valor.get("components")
    try:
        if componentes is not None:
            componentes = tuple(float(c) for c in componentes)
            if len(componentes) != 3:
                raise ValueError("components precisa de três números")
        if espaco == "oklch" and componentes:
            declarada = componentes, cor.oklch_para_hex(*componentes)
        elif espaco == "srgb" and componentes:
            declarada = cor.srgb_para_oklch(componentes), cor.srgb_para_hex(componentes)
        else:
            declarada = None
        if not valor.get("hex"):
            if declarada is None:
                raise ValueError("cor precisa de 'hex' ou de colorSpace oklch/srgb com components")
            return declarada
        rgb = cor.hex_para_srgb(valor["hex"])
    except (TypeError, ValueError) as erro:
        raise ErroDeToken(f"{onde}: {erro}") from None
    hexa = cor.srgb_para_hex(rgb)
    if declarada and max(abs(a - b) for a, b in zip(rgb, cor.hex_para_srgb(declarada[1]))) > 2 / 255:
        raise ErroDeToken(f"{onde}: hex {hexa} e components {list(componentes)} são cores diferentes "
                          f"(os componentes dão {declarada[1]}); rode scripts/cor.py '{hexa}' e cole o valor inteiro")
    return cor.srgb_para_oklch(rgb), hexa


def rampa(L, C, H, hex_semente=None):
    """Rampa de 11 passos com a matiz travada. A semente fica intacta no
    passo de luminosidade mais próxima (a âncora); os outros passos se
    redistribuem entre ela e as pontas."""
    topo, base = L_ALVO[50], L_ALVO[950]
    if not base < L < topo:
        raise ErroDeToken(f"semente com L={L:.3f} fora do intervalo ({base}, {topo}): "
                          "clara ou escura demais para ancorar uma rampa. Preto e branco puros "
                          "não são semente: use a cor de apoio da marca ou um cinza dentro do intervalo")
    ancora = min(ANCORAS, key=lambda p: abs(L_ALVO[p] - L))
    passos = {}
    for p in PASSOS:
        if p == ancora:
            l = L
        elif p < ancora:
            l = L + (L_ALVO[p] - L_ALVO[ancora]) * (topo - L) / (topo - L_ALVO[ancora])
        else:
            l = L - (L_ALVO[ancora] - L_ALVO[p]) * (L - base) / (L_ALVO[ancora] - base)
        passos[str(p)] = _token_cor(l, C * FATOR_CROMA[p] / FATOR_CROMA[ancora], H)
    if hex_semente:
        passos[str(ancora)]["$value"]["hex"] = hex_semente
    return passos, ancora


def rampa_neutra(H, croma):
    passos = {"0": _token_cor(1.0, 0.0, H)}
    for p in PASSOS:
        passos[str(p)] = _token_cor(L_ALVO[p], croma, H)
    return passos


def rampa_de_estado(H, croma):
    """Rampa sem semente: a luminosidade de cada passo é a de L_ALVO, igual
    em todos os estados e no neutro. O passo 700 de erro e o de sucesso
    pesam o mesmo, e um papel que passa no contraste com uma família passa
    com as outras."""
    return {str(p): _token_cor(L_ALVO[p], croma * FATOR_CROMA[p], H) for p in PASSOS}


def _e_numero(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool)


def escala_tipografica(config):
    """Sete tamanhos em px inteiros: `xs` é o piso, `sm` o meio do caminho
    até a base, `md` a base e os quatro de cima são base × razão^passo.
    Devolve uma lista de (nome, px, conta, uso)."""
    onde = "$extensions['kit.marca'].type"
    if not isinstance(config, dict):
        raise ErroDeToken(f"{onde} é obrigatório: base, ratio e usos da escala tipográfica")
    base, razao = config.get("base", BASE_DE_FONTE[0]), config.get("ratio")
    if not _e_numero(base) or not BASE_DE_FONTE[0] <= base <= BASE_DE_FONTE[1]:
        raise ErroDeToken(f"{onde}.base precisa ficar entre {BASE_DE_FONTE[0]} e {BASE_DE_FONTE[1]} px, não {base!r}")
    if not _e_numero(razao) or not RAZAO_DE_ESCALA[0] <= razao <= RAZAO_DE_ESCALA[1]:
        raise ErroDeToken(f"{onde}.ratio precisa ficar entre {RAZAO_DE_ESCALA[0]:g} e {RAZAO_DE_ESCALA[1]:g}, "
                          f"não {razao!r}: abaixo disso os tamanhos não se distinguem, acima a capa não cabe na tela")
    passos = {**PASSOS_DE_ESCALA, **config.get("steps", {})}
    acima = TAMANHOS[3:]
    if set(passos) != set(acima) or not all(_e_numero(passos[n]) and passos[n] > 0 for n in acima) \
            or any(passos[a] >= passos[b] for a, b in zip(acima, acima[1:])):
        raise ErroDeToken(f"{onde}.steps precisa de um expoente positivo e crescente para cada um de: "
                          + ", ".join(acima))
    razao_txt = f"{razao:g}".replace(".", ",")
    escala = [("xs", PISO_DE_FONTE, "piso"),
              ("sm", round((PISO_DE_FONTE + base) / 2), "meio entre o piso e a base"),
              ("md", round(base), "base")]
    escala += [(n, round(base * razao ** passos[n]), f"base × {razao_txt}^{passos[n]:g}".replace(".", ","))
               for n in acima]
    for (a, pa, _), (b, pb, _) in zip(escala, escala[1:]):
        if pb < pa * SALTO_MINIMO:
            raise ErroDeToken(f"{onde}: {b} ({pb} px) fica a menos de 12% de {a} ({pa} px); "
                              "aumente a razão, a base ou o expoente desse tamanho")
    usos = config.get("usos", {})
    sem_uso = [n for n in TAMANHOS if not usos.get(n)]
    if sem_uso:
        raise ErroDeToken(f"{onde}.usos precisa dizer para que serve cada tamanho; falta: " + ", ".join(sem_uso))
    return [(nome, px, conta, usos[nome]) for nome, px, conta in escala]


def conferir_estrategia(estrategia, lidas):
    """Confere o número de sementes e a distância de matiz que a
    estratégia declarada promete. `lidas` é {nome: ((L, C, H), hex)}."""
    onde = "$extensions['kit.marca'].palette.strategy"
    if estrategia not in ESTRATEGIAS:
        raise ErroDeToken(f"{onde} precisa ser uma de: {', '.join(ESTRATEGIAS)}; veio {estrategia!r}")
    regra = ESTRATEGIAS[estrategia]
    minimo, maximo = regra["sementes"]
    if not minimo <= len(lidas) <= maximo:
        quantas = str(minimo) if minimo == maximo else f"de {minimo} a {maximo}"
        raise ErroDeToken(f"{onde} '{estrategia}' pede {quantas} semente(s); seed tem {len(lidas)}: "
                          + ", ".join(lidas))
    (_, croma_marca, matiz_marca), _ = lidas["brand"]
    if estrategia != "alto-contraste" and croma_marca < CROMA_ACROMATICO:
        raise ErroDeToken(f"{onde} '{estrategia}' pede seed.brand com cor (croma a partir de "
                          f"{CROMA_ACROMATICO:g}); marca cinza usa 'alto-contraste'")
    perto, longe = regra.get("distancia", (None, None))
    for nome, ((_, croma, matiz), _) in lidas.items():
        if nome == "brand" or (perto is None and longe is None):
            continue
        distancia = cor.distancia_matiz(matiz, matiz_marca)
        if croma < CROMA_ACROMATICO:
            raise ErroDeToken(f"seed.{nome} é cinza (croma {croma:.3f}): '{estrategia}' compara matizes")
        if (perto is not None and distancia < perto) or (longe is not None and distancia > longe):
            faixa = f"a {perto} graus ou mais" if longe is None else f"entre {perto} e {longe} graus"
            raise ErroDeToken(f"seed.{nome} fica a {distancia:.0f} graus de seed.brand; '{estrategia}' pede {faixa}")


def _referencia(familia, passo):
    return "{color.%s.%s}" % (familia, passo)


def papeis_da_semente(nome, passos, ancora, neutros):
    """Apelidos gerados em color.<semente>: `base` é a semente exata;
    `action`, `action-hover` e `on-action` formam o fundo de ação mais
    próximo da semente que se destaca 3:1 dos fundos claros e em que um
    rótulo claro ou escuro alcança 4,5:1, também sob o cursor.
    Devolve (apelidos, passo de ação)."""
    def contraste(passo, neutro):
        return cor.contraste(passos[str(passo)]["$value"]["hex"], neutros[neutro]["$value"]["hex"])

    def serve(passo, vizinho, tinta):
        return (contraste(passo, FUNDO_CLARO_LIMITE) >= CONTRASTE_DE_CONTROLE
                and all(contraste(p, tinta) >= CONTRASTE_DE_ROTULO for p in (passo, vizinho)))

    internos = PASSOS[1:-1]
    for passo in sorted(internos, key=lambda p: (abs(PASSOS.index(p) - PASSOS.index(ancora)), -p)):
        i = PASSOS.index(passo)
        # O realce escurece sob rótulo claro e clareia sob rótulo escuro:
        # nos dois casos o contraste do rótulo sobe em vez de cair.
        for tinta, vizinho in ((TINTAS[0], PASSOS[i + 1]), (TINTAS[1], PASSOS[i - 1])):
            if serve(passo, vizinho, tinta):
                return {
                    "base": {"$value": _referencia(nome, ancora),
                             "$description": "Cor exata da semente"},
                    "action": {"$value": _referencia(nome, passo),
                               "$description": "Passo mais próximo da semente que se destaca do fundo claro e sustenta rótulo a 4,5:1"},
                    "action-hover": {"$value": _referencia(nome, vizinho),
                                     "$description": "Passo vizinho, para a ação sob o cursor"},
                    "on-action": {"$value": _referencia("neutral", tinta),
                                  "$description": "Tinta do rótulo sobre action"},
                }, passo
    raise ErroDeToken(f"seed.{nome}: nenhum passo da rampa serve de fundo de ação "
                      f"({CONTRASTE_DE_CONTROLE}:1 contra o fundo claro e rótulo a {CONTRASTE_DE_ROTULO}:1)")


def _matiz_livre(matiz, ocupadas, vizinhas):
    """Devolve a matiz pedida ou, se ela colidir com uma cor de marca,
    a alternativa a SEPARACAO_MINIMA graus que fica mais longe das demais."""
    colisao = [o for o in ocupadas if cor.distancia_matiz(matiz, o) < SEPARACAO_MINIMA]
    if not colisao:
        return matiz
    candidatas = [(colisao[0] + s * SEPARACAO_MINIMA) % 360 for s in (1, -1)]
    todas = list(ocupadas) + list(vizinhas)

    def folga(candidata):
        # Além da separação mínima, distância a mais não é vantagem: no
        # empate ganha a candidata mais perto da matiz pedida, para o verde
        # de sucesso continuar verde.
        menor = min(cor.distancia_matiz(candidata, o) for o in todas)
        return round(min(menor, SEPARACAO_MINIMA), 6), -cor.distancia_matiz(candidata, matiz)

    return max(candidatas, key=folga)


class Marca:
    def __init__(self, raiz=KIT):
        self.raiz = Path(raiz)
        self.manual = self.raiz / "manual"
        self.caminho = self.raiz / "tokens.json"
        try:
            fonte = json.loads(self.caminho.read_text(encoding="utf-8"))
        except OSError as erro:
            raise ErroDeToken(f"não consegui ler {self.caminho}: {erro.strerror}") from None
        except ValueError as erro:
            raise ErroDeToken(f"{self.caminho} não é JSON válido: {erro}") from None
        if not isinstance(fonte, dict):
            raise ErroDeToken(f"{self.caminho} precisa ser um objeto JSON")
        self.config = fonte.get("$extensions", {}).get(EXT, {})
        self.avisos = []
        self.familias = {}
        self.arvore = self._derivar(fonte)
        self.tokens = {}
        self._achatar(self.arvore, [], None)
        if self.estrategia == "neutra-com-acento":
            for modo in ("light", "dark"):
                final, _ = self.resolver("logo.color", modo)
                if not final.startswith("color.neutral."):
                    raise ErroDeToken("palette.strategy 'neutra-com-acento': logo.color precisa apontar para um "
                                      f"neutro nos dois modos; aponta para {final}. A semente fica só no acento")

    def _derivar(self, fonte):
        sementes = {n: t for n, t in fonte.get("seed", {}).items() if not n.startswith("$")}
        if "brand" not in sementes:
            raise ErroDeToken("seed.brand é obrigatória")
        cores = {"$type": "color"}
        lidas = {}
        for nome, token in sementes.items():
            if not isinstance(token, dict) or "$value" not in token:
                raise ErroDeToken(f"seed.{nome} precisa de $value")
            lidas[nome] = ler_cor(token["$value"], f"seed.{nome}")
        self.estrategia = self.config.get("palette", {}).get("strategy")
        conferir_estrategia(self.estrategia, lidas)
        self.sementes = list(lidas)
        matizes_marca = [lch[2] for lch, _ in lidas.values() if lch[1] >= CROMA_ACROMATICO]
        (_, croma_marca, matiz_marca), _ = lidas["brand"]

        neutro = self.config.get("neutral", {})
        matiz_neutra = neutro.get("hue", matiz_marca)
        croma_neutro = neutro.get("chroma", 0.012)
        if "hue" not in neutro and croma_marca < CROMA_ACROMATICO and croma_neutro:
            croma_neutro = 0
            self.avisos.append("seed.brand é acromática (croma abaixo de "
                               f"{CROMA_ACROMATICO:g}): neutros sem tinta. Para tingir, defina neutral.hue")
        neutros = rampa_neutra(matiz_neutra, croma_neutro)

        for nome, ((L, C, H), hexa) in lidas.items():
            cores[nome], ancora = rampa(L, C, H, hexa)
            apelidos, acao = papeis_da_semente(nome, cores[nome], ancora, neutros)
            cores[nome].update(apelidos)
            self.familias[nome] = {"matiz": H, "ancora": ancora, "acao": acao, "origem": "semente"}
            if acao != ancora:
                self.avisos.append(
                    f"seed.{nome} cai no passo {ancora}, que não serve de fundo de ação "
                    f"({CONTRASTE_DE_CONTROLE}:1 contra o fundo claro e rótulo a {CONTRASTE_DE_ROTULO}:1); "
                    f"color.{nome}.action usa o passo {acao}. A cor exata segue em color.{nome}.base")

        cores["neutral"] = neutros
        self.familias["neutral"] = {"matiz": matiz_neutra, "ancora": None,
                                    "origem": "neutro tingido" if croma_neutro else "neutro sem tinta"}

        estados = {**ESTADOS, **self.config.get("states", {})}
        pedidas = {n: h for n, h in estados["hues"].items() if n not in sementes}
        for nome, matiz in pedidas.items():
            vizinhas = [h for n, h in pedidas.items() if n != nome]
            livre = _matiz_livre(matiz, matizes_marca, vizinhas)
            if livre != matiz:
                self.avisos.append(
                    f"estado '{nome}': matiz {matiz:g} fica a menos de {SEPARACAO_MINIMA} graus "
                    f"de uma cor de marca; deslocada para {livre:.0f}")
            cores[nome] = rampa_de_estado(livre, estados["chroma"])
            self.familias[nome] = {"matiz": livre, "ancora": None, "origem": "estado"}

        if "size" in fonte.get("font", {}):
            raise ErroDeToken("font.size é gerado da razão em $extensions['kit.marca'].type: remova o grupo da fonte")
        self.escala = escala_tipografica(self.config.get("type"))
        tamanhos = {"$type": "dimension"}
        for nome, px, _, uso in self.escala:
            tamanhos[nome] = {"$value": {"value": px / 16, "unit": "rem"}, "$description": uso}

        arvore = {}
        for chave, valor in copy.deepcopy(fonte).items():
            arvore[chave] = valor
            if chave == "seed":
                arvore["color"] = cores
        arvore.setdefault("font", {})["size"] = tamanhos
        return arvore

    def _achatar(self, no, caminho, tipo):
        tipo = no.get("$type", tipo)
        if "$value" in no:
            self.tokens[".".join(caminho)] = {
                "tipo": tipo,
                "valor": no["$value"],
                "dark": no.get("$extensions", {}).get(EXT, {}).get("dark"),
                "reduced": no.get("$extensions", {}).get(EXT, {}).get("reduced"),
                "mola": no.get("$extensions", {}).get(EXT, {}).get("mola"),
                "descricao": no.get("$description", ""),
            }
            return
        for chave, filho in no.items():
            if not chave.startswith("$") and isinstance(filho, dict):
                self._achatar(filho, caminho + [chave], tipo)

    @staticmethod
    def alvo(valor):
        m = ALIAS.match(valor) if isinstance(valor, str) else None
        return m.group(1) if m else None

    def e_semantico(self, caminho):
        return self.alvo(self.tokens[caminho]["valor"]) is not None

    def resolver(self, caminho, modo="light"):
        """Segue as referências até um valor literal. Devolve (caminho final, valor)."""
        visitados = []
        while True:
            if caminho not in self.tokens:
                origem = f" (referenciado por {visitados[-1]})" if visitados else ""
                raise ErroDeToken(f"token inexistente: {caminho}{origem}")
            if caminho in visitados:
                raise ErroDeToken("referência circular: " + " -> ".join(visitados + [caminho]))
            visitados.append(caminho)
            token = self.tokens[caminho]
            valor = token["dark"] if modo == "dark" and token["dark"] else token["valor"]
            proximo = self.alvo(valor)
            if proximo is None:
                return caminho, valor
            caminho = proximo

    def hex(self, caminho, modo="light"):
        final, valor = self.resolver(caminho, modo)
        if self.tokens[final]["tipo"] != "color":
            raise ErroDeToken(f"{caminho} não resolve para uma cor")
        return valor["hex"]

    def medir_contraste(self):
        """Uma linha por par texto x fundo declarado, medido nos dois modos."""
        linhas = []
        for i, par in enumerate(self.config.get("contrast", [])):
            if not isinstance(par, dict) or any(c not in par for c in ("uso", "fg", "bg", "min")):
                raise ErroDeToken(f"contrast[{i}] precisa de uso, fg, bg e min: "
                                  + json.dumps(par, ensure_ascii=False))
            fundos = par["bg"] if isinstance(par["bg"], list) else [par["bg"]]
            minimo = par["min"]
            if self.estrategia == "alto-contraste":
                minimo = max(minimo, next(piso for desde, piso in PISOS_DE_ALTO_CONTRASTE if minimo >= desde))
            for fundo in fundos:
                linha = {"uso": par["uso"], "fg": par["fg"], "bg": fundo, "min": minimo}
                for modo in ("light", "dark"):
                    linha[modo] = cor.contraste(self.hex(par["fg"], modo), self.hex(fundo, modo))
                linhas.append(linha)
        return linhas

    def textos_sem_par(self):
        """Papéis de cor de texto que não são primeiro plano de nenhum par
        declarado: cor de texto sem par é combinação que ninguém mediu."""
        com_par = {par["fg"] for par in self.config.get("contrast", [])}
        return [c for c, t in self.tokens.items()
                if t["tipo"] == "color" and self.e_semantico(c) and not c.startswith("color.")
                and any(s == "text" or s.endswith("-text") for s in c.split("."))
                and c not in com_par]

    def sementes_sem_par(self):
        """Sementes que nenhum papel medido usa: cor de marca que entra na
        paleta sem função, ou com função que ninguém testou."""
        medidos = set()
        for par in self.config.get("contrast", []):
            medidos.add(par["fg"])
            medidos.update(par["bg"] if isinstance(par["bg"], list) else [par["bg"]])
        usadas = set()
        for caminho in medidos:
            for modo in ("light", "dark"):
                usadas.add(self.resolver(caminho, modo)[0].split(".")[1])
        return [nome for nome in self.sementes if nome not in usadas]

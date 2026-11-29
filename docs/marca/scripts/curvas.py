#!/usr/bin/env python3
"""Converte um texto em curvas a partir de uma fonte TrueType e imprime o
SVG do nome, sem <text> e sem depender da fonte instalada. Serve ao nome
que não cabe no desenho com primitivas: longo, com maiúsculas, com serifa.

Lê só contornos TrueType (tabela glyf, arquivo .ttf estático). Não lê
OpenType com contornos CFF (.otf), não aplica kerning nem ligaduras e, em
fonte variável, usa a instância padrão. Confira a licença da fonte antes:
o resultado é obra derivada dela.

Uso: python3 scripts/curvas.py fonte.ttf "Texto" [--corpo 16] [--espaco 0] > manual/assets/nome.svg
  --corpo   tamanho do corpo (em), em unidades do viewBox
  --espaco  espaço a mais entre letras, em milésimos do corpo
"""
import struct
import sys


class ErroDeFonte(Exception):
    pass


class Fonte:
    def __init__(self, caminho):
        with open(caminho, "rb") as arquivo:
            self.dados = dados = arquivo.read()
        if dados[:4] not in (b"\x00\x01\x00\x00", b"true"):
            raise ErroDeFonte("o arquivo não é TrueType com contornos glyf (.ttf); OpenType CFF (.otf) não é lido")
        quantas = struct.unpack(">H", dados[4:6])[0]
        self.tabelas = {}
        for i in range(quantas):
            nome, _, inicio, _ = struct.unpack(">4sLLL", dados[12 + 16 * i:28 + 16 * i])
            self.tabelas[nome.decode("latin-1")] = inicio
        for nome in ("head", "maxp", "hhea", "hmtx", "cmap", "loca", "glyf"):
            if nome not in self.tabelas:
                raise ErroDeFonte(f"a fonte não tem a tabela {nome}")
        head = self.tabelas["head"]
        self.em = struct.unpack(">H", dados[head + 18:head + 20])[0]
        self.loca_longa = struct.unpack(">h", dados[head + 50:head + 52])[0] == 1
        self.avancos = struct.unpack(">H", dados[self.tabelas["hhea"] + 34:self.tabelas["hhea"] + 36])[0]
        self.mapa = self._ler_cmap()

    def _ler_cmap(self):
        dados, base = self.dados, self.tabelas["cmap"]
        subtabelas = {}
        for i in range(struct.unpack(">H", dados[base + 2:base + 4])[0]):
            _, _, deslocamento = struct.unpack(">HHL", dados[base + 4 + 8 * i:base + 12 + 8 * i])
            subtabelas[struct.unpack(">H", dados[base + deslocamento:base + deslocamento + 2])[0]] = base + deslocamento
        mapa = {}
        if 12 in subtabelas:
            t = subtabelas[12]
            for i in range(struct.unpack(">L", dados[t + 12:t + 16])[0]):
                primeiro, ultimo, glifo = struct.unpack(">LLL", dados[t + 16 + 12 * i:t + 28 + 12 * i])
                for codigo in range(primeiro, ultimo + 1):
                    mapa[codigo] = glifo + codigo - primeiro
        elif 4 in subtabelas:
            t = subtabelas[4]
            n = struct.unpack(">H", dados[t + 6:t + 8])[0] // 2
            fins = struct.unpack(f">{n}H", dados[t + 14:t + 14 + 2 * n])
            inicios = struct.unpack(f">{n}H", dados[t + 16 + 2 * n:t + 16 + 4 * n])
            deltas = struct.unpack(f">{n}h", dados[t + 16 + 4 * n:t + 16 + 6 * n])
            faixas = t + 16 + 6 * n
            for i in range(n):
                salto = struct.unpack(">H", dados[faixas + 2 * i:faixas + 2 * i + 2])[0]
                for codigo in range(inicios[i], fins[i] + 1):
                    if codigo == 0xFFFF:
                        continue
                    if salto:
                        onde = faixas + 2 * i + salto + 2 * (codigo - inicios[i])
                        glifo = struct.unpack(">H", dados[onde:onde + 2])[0]
                        glifo = (glifo + deltas[i]) & 0xFFFF if glifo else 0
                    else:
                        glifo = (codigo + deltas[i]) & 0xFFFF
                    mapa[codigo] = glifo
        else:
            raise ErroDeFonte("a fonte não tem cmap de formato 4 nem 12")
        return mapa

    def avanco(self, glifo):
        base = self.tabelas["hmtx"] + 4 * min(glifo, self.avancos - 1)
        return struct.unpack(">H", self.dados[base:base + 2])[0]

    def contornos(self, glifo, nivel=0):
        """Lista de contornos; cada um, uma lista de (x, y, na_curva)."""
        dados, loca = self.dados, self.tabelas["loca"]
        if self.loca_longa:
            inicio, fim = struct.unpack(">LL", dados[loca + 4 * glifo:loca + 4 * glifo + 8])
        else:
            inicio, fim = (2 * v for v in struct.unpack(">HH", dados[loca + 2 * glifo:loca + 2 * glifo + 4]))
        if inicio == fim:
            return []
        p = self.tabelas["glyf"] + inicio
        quantos = struct.unpack(">h", dados[p:p + 2])[0]
        p += 10
        if quantos < 0:
            return self._composto(p, nivel)
        fins = struct.unpack(f">{quantos}H", dados[p:p + 2 * quantos])
        p += 2 * quantos
        p += 2 + struct.unpack(">H", dados[p:p + 2])[0]
        total = fins[-1] + 1 if fins else 0
        marcas = []
        while len(marcas) < total:
            marca = dados[p]
            p += 1
            repete = 1
            if marca & 8:
                repete += dados[p]
                p += 1
            marcas += [marca] * repete
        eixos = []
        for curto, mesmo in ((2, 16), (4, 32)):
            valor, valores = 0, []
            for marca in marcas:
                if marca & curto:
                    valor += dados[p] if marca & mesmo else -dados[p]
                    p += 1
                elif not marca & mesmo:
                    valor += struct.unpack(">h", dados[p:p + 2])[0]
                    p += 2
                valores.append(valor)
            eixos.append(valores)
        pontos = [(x, y, bool(marca & 1)) for x, y, marca in zip(eixos[0], eixos[1], marcas)]
        return [pontos[a:b + 1] for a, b in zip((0, *(f + 1 for f in fins)), fins)]

    def _composto(self, p, nivel):
        if nivel > 4:
            raise ErroDeFonte("glifo composto com aninhamento demais")
        dados, contornos = self.dados, []
        while True:
            marcas, glifo = struct.unpack(">HH", dados[p:p + 4])
            p += 4
            if not marcas & 2:
                raise ErroDeFonte("glifo composto ancorado por ponto não é lido")
            if marcas & 1:
                dx, dy = struct.unpack(">hh", dados[p:p + 4])
                p += 4
            else:
                dx, dy = struct.unpack(">bb", dados[p:p + 2])
                p += 2
            if marcas & (8 | 0x40 | 0x80):
                raise ErroDeFonte("glifo composto com escala ou rotação não é lido")
            contornos += [[(x + dx, y + dy, na_curva) for x, y, na_curva in contorno]
                          for contorno in self.contornos(glifo, nivel + 1)]
            if not marcas & 0x20:
                return contornos


def caminho(contorno):
    """Trechos de um contorno TrueType: ('M'|'L'|'Q', pontos). Entre dois
    pontos de controle seguidos há um ponto na curva implícito, no meio."""
    def meio(a, b):
        return (a[0] + b[0]) / 2, (a[1] + b[1]) / 2

    pontos = list(contorno)
    if not pontos[0][2]:
        pontos = [pontos[-1]] + pontos[:-1] if pontos[-1][2] else [(*meio(pontos[-1], pontos[0]), True)] + pontos
    inicio = pontos[0][:2]
    trechos, controle = [("M", [inicio])], None
    for x, y, na_curva in pontos[1:] + [pontos[0]]:
        if na_curva:
            trechos.append(("Q", [controle, (x, y)]) if controle else ("L", [(x, y)]))
            controle = None
        else:
            if controle:
                trechos.append(("Q", [controle, meio(controle, (x, y))]))
            controle = (x, y)
    return trechos


def nome_em_curvas(fonte, texto, corpo, espaco):
    escala = corpo / fonte.em
    trechos, caneta = [], 0.0
    for letra in texto:
        if ord(letra) not in fonte.mapa or (not fonte.mapa[ord(letra)] and not letra.isspace()):
            raise ErroDeFonte(f"a fonte não tem a letra {letra!r}")
        glifo = fonte.mapa[ord(letra)]
        for contorno in fonte.contornos(glifo):
            trechos += [(comando, [(caneta + x * escala, y * escala) for x, y in pontos])
                        for comando, pontos in caminho(contorno)]
        caneta += fonte.avanco(glifo) * escala + espaco * corpo / 1000
    todos = [ponto for _, pontos in trechos for ponto in pontos]
    if not todos:
        raise ErroDeFonte("o texto não tem contorno")
    # A caixa é a dos pontos, com os de controle: sobra folga mínima no
    # topo das curvas e nada da arte fica fora do viewBox.
    esquerda, direita = min(x for x, _ in todos), max(x for x, _ in todos)
    topo, base = max(y for _, y in todos), min(min(y for _, y in todos), 0.0)

    def n(valor):
        return f"{valor:.2f}".rstrip("0").rstrip(".")

    d = "".join(comando + " ".join(f"{n(x - esquerda)} {n(topo - y)}" for x, y in pontos)
                for comando, pontos in _fechar(trechos))
    largura, altura = direita - esquerda, topo - base
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n(largura)} {n(altura)}">\n'
            f'  <path fill="currentColor" d="{d}"/>\n</svg>\n'), topo - base, topo


def _fechar(trechos):
    """Intercala o Z que fecha cada contorno antes do M seguinte."""
    saida = []
    for comando, pontos in trechos:
        if comando == "M" and saida:
            saida.append(("Z", []))
        saida.append((comando, pontos))
    return saida + [("Z", [])]


def altura_de(fonte, letra, corpo):
    contornos = fonte.contornos(fonte.mapa.get(ord(letra), 0))
    return max((y for contorno in contornos for _, y, _ in contorno), default=0) * corpo / fonte.em


def main(argv):
    opcoes = {"--corpo": 16.0, "--espaco": 0.0}
    argumentos = list(argv[1:])
    try:
        for opcao in opcoes:
            if opcao in argumentos:
                i = argumentos.index(opcao)
                opcoes[opcao] = float(argumentos[i + 1])
                del argumentos[i:i + 2]
        if len(argumentos) != 2 or opcoes["--corpo"] <= 0:
            raise ValueError
    except (ValueError, IndexError):
        print('uso: python3 curvas.py fonte.ttf "Texto" [--corpo 16] [--espaco 0]', file=sys.stderr)
        return 2
    try:
        fonte = Fonte(argumentos[0])
        svg, altura, topo = nome_em_curvas(fonte, argumentos[1], opcoes["--corpo"], opcoes["--espaco"])
    except (ErroDeFonte, OSError, struct.error, IndexError) as erro:
        print(f"erro: {erro}", file=sys.stderr)
        return 2
    sys.stdout.write(svg)
    corpo = opcoes["--corpo"]
    print(f"altura {altura:.2f}, linha de base a {topo:.2f} do topo; altura de x {altura_de(fonte, 'x', corpo):.2f}, "
          f"versal {altura_de(fonte, 'H', corpo):.2f} (unidades do viewBox)", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

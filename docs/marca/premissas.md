# Premissas da marca shellview

Registro de 29/11/2026. A entrevista da skill `marca` foi respondida sem o dono do projeto, a partir de `docs/VISAO.md` e do mockup `docs/mockup/shellview.html`. Cada resposta abaixo é premissa: a escolha final de direção e de símbolo é do dono.

## Rodada 1: o projeto

| Pergunta | Resposta assumida | De onde veio |
| --- | --- | --- |
| O que é e para quem | shellview é um cliente de acesso remoto para técnicos de suporte, que abre VNC, SSH e SFTP do mesmo host numa janela. | `docs/VISAO.md`, seção Problema |
| Personalidade | preciso (não frio), discreto (não apagado), direto (não seco) | público de suporte, uso por horas seguidas, tela remota e terminal ocupam o centro |
| O que já existe | só o nome, sempre em minúsculas. O quadrado índigo com `>_` do mockup é marcador provisório: o mesmo ícone identifica a coluna SSH e os blocos "Sem tela". | mockup, `.logo` e `ICONS.terminal` |

## Rodada 2: direção

Direção descartada de saída, por ser a que a categoria produz sem pensar: fundo quase preto, acento neon e ícone de prompt.

Prancha: `docs/ux/capturas/marca-direcoes.png`.

| Direção | Cor | Forma | Símbolo | Avaliação |
| --- | --- | --- | --- | --- |
| A. Técnica, precisa | neutro com acento ciano-petróleo `#0f8b8d` | raio 4, traço 1 | três barras: a sessão SFTP, VNC, SSH | recomendada |
| B. Brutalista de terminal | laranja `#d9480f`, alto contraste | raio 0, versal em mono | s angular com cursor em bloco | o laranja (matiz 38) fica a 11 graus do vermelho de erro e a 42 do âmbar de atenção |
| C. Geométrica | índigo `#6457d6`, monocromática | pílula | prompt com anel | repete a cor do serviço VNC e do grupo índigo do mockup; raio de pílula custa altura em tela densa |

Escolha do dono em 29/11/2026: direção A, com o símbolo de três barras.

Recomendação: A. O acento fica a 47 graus do verde de "ligado" e a 48 do azul dos vizinhos de categoria (RealVNC, TeamViewer, Remmina); o raio e o movimento já são os que o `egui` desenha sem adaptação.

## Rodada 3: símbolo

Prancha: `docs/ux/capturas/marca-simbolos.png`, em 128, 32 e 16 px, claro e escuro.

| Candidato | Ideia | Avaliação |
| --- | --- | --- |
| 1. Barras | metáfora do produto: larguras X, 3X e 2X | recomendado: a 16 px os dois vãos continuam abertos, e o desenho são três retângulos em `egui` |
| 2. s angular | inicial | lê como 5 ou como 2 quando espelhado |
| 3. Prompt e quadro | abstrato: shell + view | a 16 px o quadro fecha; a seta repete o ícone de terminal |

## Decisões derivadas

- Estratégia de paleta `neutra-com-acento`: o logo é neutro (quase preto no claro, branco no escuro); o ciano fica para seleção, foco e ação principal.
- Nome desenhado à mão no mesmo X do símbolo. `scripts/curvas.py` só lê `.ttf` e a Inter instalada nesta máquina é `.otf`.
- Famílias: Inter (interface) e JetBrains Mono (terminal e tudo que se copia), ambas OFL-1.1.
- `logo.distancia` vale 2X, o dobro do vão entre as barras, para o nome não ser lido como quarta barra.

## Não verificado

- Registro do nome e de domínio, INPI e lojas de aplicativo.
- As amostras de fonte das pranchas caíram no substituto da pilha: IBM Plex Sans, Outfit, DM Sans, Space Grotesk e JetBrains Mono não estão instaladas nesta máquina.
- O manual foi aberto só no Chrome 1360 px, tema claro; outros navegadores e a largura de 420 px não foram conferidos.

# Auditoria do app contra o mockup

Levantamento de 01/12/2026, commit `f252389`. Compara o app egui (`target/release/shellview`) com `docs/mockup/shellview.html`, elemento a elemento. Nada foi corrigido; a lista serve para decidir as correções.

## Método

- Mockup aberto no Chrome headless em 1440x900, tema Escuro; posição, tamanho, fonte e cor lidos do DOM (`getBoundingClientRect` e estilo computado).
- App rodando em Xvfb 1440x900 com `xdotool`; medidas tiradas dos pixels das capturas. Catálogo de teste com as mesmas 14 conexões e grupos dos dados do mockup, mais duas conexões reais ao `sshd` em Docker (127.0.0.1:2222) e um Xvnc em Docker para a tela.
- Larguras de 1024 e 720 e os temas Claro, Nord, Alto contraste e Dracula conferidos nas telas principais.
- Severidade: **bloqueia** (o fluxo não funciona ou quebra), **visível** (qualquer pessoa nota), **detalhe** (só medindo).
- Capturas em [auditoria-mockup/](auditoria-mockup/), mockup à esquerda (ou em cima, nas faixas largas).
- Itens marcados "(já registrado)" constam do `ROADMAP.md` ou do handoff da F6.
- Cada área termina com "Conferido e igual" e "Não verificado"; o que está em "Não verificado" não foi comparado e pode esconder mais defeitos.

## Resumo

| Área | Escopo | Bloqueia | Visível | Detalhe | Total |
|------|--------|---------:|--------:|--------:|------:|
| CAT | Casca e catálogo | 3 | 40 | 17 | 60 |
| SES | Sessão SSH, SFTP e VNC | 2 | 30 | 12 | 44 |
| EDI | Editor de conexão, importação e diálogos de grupo | 3 | 22 | 10 | 35 |
| CFG | Configurações, temas, comandos, mural e equipe | 2 | 37 | 18 | 57 |
| | Total | 10 | 129 | 57 | 196 |

### Bloqueiam

- CAT-25: excluir grupo com conexões fica bloqueado
- CAT-31: arrastar conexão para um grupo não move
- CAT-37: janela de atalhos (F1) não existe
- SES-19: rolar a sessão empilhada pinta as barras das colunas por cima das abas
- SES-30: na largura padrão (420 px) o "+" e o "+N" ficam em cima de "Comandos"
- EDI-03: depois do erro em Host, a primeira tecla tira o foco do campo
- EDI-04: clicar no seletor de cor do grupo fecha o menu e não abre nada
- EDI-05: não existe "Credenciais padrão do grupo" nem herança no editor
- CFG-07: em 720 px a janela é cortada dos dois lados
- CFG-09: faltam as seções Conexão e Dados

### Padrões que se repetem

- Janela que muda de largura com o conteúdo: Configurações (762 a 917 px conforme a seção; o mockup tem 760x540 fixos), editor de conexão (760 para cerca de 1128 px com "Agente SSH"), editor de tema. Ver CFG-01 a CFG-06, EDI-01, CFG-41.
- Controle desenhado sobre outro: "+" das abas do terminal em cima de "Comandos" (SES-30), barras de coluna por cima das abas ao rolar (SES-19), chips sobre "Desconectar" em 720 px, cartões cortados na borda da janela (CFG-08).
- Barra que não se adapta à largura: em 1024 e 720 px a busca encolhe e botões saem cortados, onde o mockup troca para só ícone ou recolhe no "…" (CAT-35, SES-16, CFG-07).
- Menus de contexto com itens, ícones e atalhos diferentes do mockup, ou ausentes (aba, terminal, conexão, grupo).
- Partes do mockup sem equivalente no app: janela de atalhos (F1), seções Conexão e Dados das Configurações, credenciais padrão do grupo, cor do grupo, menu dividido de "Nova conexão", barra do VNC (qualidade, teclas, área de transferência, captura, tela cheia), coluna SFTP no desenho antigo.

## CAT: Casca e catálogo

Medidas em px na janela 1440x900, tema escuro, salvo indicação. Mockup medido pelo DOM (CDP); app medido nos pixels da captura. Código em `crates/shellview/src/`. Capturas em `docs/auditoria-mockup/`: lado a lado com o mockup à esquerda; nas faixas largas, empilhadas com o mockup em cima.

#### CAT-01: logo da marca ausente na lateral
- Tela: casca, topo da lateral
- Elemento: marca
- Mockup: símbolo de 3 barras (16x16, x12 y10) + logotipo "shellview" em SVG (77x16, x32), cor #f2f8f8; conjunto ocupa x12-108, y10-25 (linha ~1100 do HTML, `.brand`)
- App: só o texto "shellview" em fonte de interface 16 px semibold, x8-80, y15-28, cor #d3d9d9 (mais apagada); sem símbolo
- Severidade: visível
- Código: `catalog_view.rs:662`
- Captura: [cat-01-casca-topo.png](auditoria-mockup/cat-01-casca-topo.png)

#### CAT-02: cabeçalho da lateral sem linha inferior e com outra altura
- Tela: casca, lateral
- Elemento: faixa da marca
- Mockup: `.brand` 36 px de altura com borda inferior 1 px #373b3b em y35, alinhada com a borda da barra de abas; primeiro item da navegação em y44
- App: sem borda em y35 (a coluna x=12 é #191d1d contínuo de y0 a y44); primeiro item em y45
- Severidade: visível
- Código: `catalog_view.rs:652` (sidebar_ui)
- Captura: [cat-01-casca-topo.png](auditoria-mockup/cat-01-casca-topo.png)

#### CAT-03: botão de recolher a lateral fora de posição
- Tela: casca, lateral
- Elemento: botão recolher (ícone de painel)
- Mockup: botão 24x24 em x203 y6; desenho do ícone em x208-221, y11-24
- App: desenho em x204-217, y15-28 (4 px à esquerda e 4 px abaixo)
- Severidade: detalhe
- Código: `catalog_view.rs:664`
- Captura: [cat-01-casca-topo.png](auditoria-mockup/cat-01-casca-topo.png)

#### CAT-04: "Ctrl+," ausente ao lado de Configurações
- Tela: casca, rodapé da lateral
- Elemento: botão Configurações
- Mockup: botão 215x28 com ícone, rótulo 13 px/500 e `<kbd>Ctrl+,</kbd>` à direita (55x16, x157-212, borda #6c7171, fundo #191d1d)
- App: só ícone e "Configurações" (x18-131); nenhuma dica de atalho
- Severidade: visível
- Código: `catalog_view.rs:757`
- Captura: [cat-02-lateral-rodape.png](auditoria-mockup/cat-02-lateral-rodape.png)

#### CAT-05: rodapé da lateral sem linha superior
- Tela: casca, rodapé da lateral
- Elemento: `.sidebar-foot`
- Mockup: borda superior 1 px #373b3b em y831 separando a árvore do botão Configurações
- App: nenhuma linha entre a árvore e Configurações (coluna x=12 contínua de y73 a y875)
- Severidade: visível
- Código: `catalog_view.rs:757`
- Captura: [cat-02-lateral-rodape.png](auditoria-mockup/cat-02-lateral-rodape.png)

#### CAT-06: barra de ferramentas 4 px mais baixa e sem a linha inferior
- Tela: catálogo
- Elemento: barra de ferramentas (`.toolbar`)
- Mockup: faixa de 44 px (y36-79) com borda inferior 1 px #373b3b em y79; campos e botões em y44-71
- App: campos e botões em y48-75; não há linha em y79
- Severidade: visível
- Código: `catalog_view.rs:498` (toolbar_ui) e `catalog_view.rs:316` (show)
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-07: linha divisória extra abaixo do título
- Tela: catálogo
- Elemento: faixa do título (`.subbar`)
- Mockup: `.subbar` sem borda; o corpo começa em y120 e o primeiro cabeçalho de grupo em y128
- App: linha 1 px #373b3b em y124, de x232 a x1439, entre o título e o corpo
- Severidade: visível
- Código: `catalog_view.rs:610`
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-08: título da tela menor
- Tela: catálogo
- Elemento: "Todas as conexões"
- Mockup: 16 px/600 #f2f8f8, texto em x248-395 (148 px de largura, 13 px de altura de caixa-alta), y93-115
- App: fonte de ~13 px semibold, texto em x248-365 (118 px, 11 px de altura); contagem "16 conexões" começa em x374 (mockup x404)
- Severidade: visível
- Código: `catalog_view.rs:316` (show; título)
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-09: "Nova conexão" sem a seta dividida e sem o menu dela
- Tela: catálogo, barra de ferramentas
- Elemento: botão dividido Nova conexão
- Mockup: `.split` de 157 px: botão primário 133x28 + botão seta 24x28 colado (borda esquerda de divisão); a seta abre menu "Uma conexão [Ctrl+N]", "Várias conexões…", separador, "Importar de outro programa…", "Importar do ~/.ssh/config…" (linha 4049)
- App: um só botão de 132 px (x1266-1397), sem seta e sem esse menu
- Severidade: visível
- Código: `catalog_view.rs:594`
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png), [cat-05-menus-barra.png](auditoria-mockup/cat-05-menus-barra.png)

#### CAT-10: botão "…" sem fundo nem borda e fora da margem
- Tela: catálogo, barra de ferramentas
- Elemento: botão "…" (mais ações)
- Mockup: `.btn.icon` 28x28 em x1396-1424, fundo #2b3030, borda #373b3b; margem direita de 16 px
- App: botão fantasma (sem fundo/borda); os três pontos ficam em x1411-1423, a ~6 px da borda direita do conteúdo
- Severidade: visível
- Código: `catalog_view.rs:604`
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-11: menu "…" com itens diferentes e sem ícones
- Tela: catálogo, menu "…"
- Elemento: menu de mais ações
- Mockup (linha 4055): "Verificar tudo", "Cancelar a verificação" (desabilitado fora de verificação), separador, "Importar de outro programa…", "Importar catálogo TOML…", "Importar do ~/.ssh/config…", "Exportar catálogo…", separador, "Onde fica o catálogo"; cada item com ícone de 14 px; largura 229 px, peso 400
- App: "Várias conexões…", separador, "Importar de outro programa…", "Importar do ~/.ssh/config…", "Importar catálogo…", "Exportar catálogo…"; sem ícones, texto em peso médio; faltam "Verificar tudo", "Cancelar a verificação" e "Onde fica o catálogo"; "Importar catálogo…" sem "TOML"
- Severidade: visível
- Código: `catalog_view.rs:605-622`
- Captura: [cat-05-menus-barra.png](auditoria-mockup/cat-05-menus-barra.png)

#### CAT-12: posição e folgas dos controles da barra de ferramentas
- Tela: catálogo, barra de ferramentas (1440)
- Elemento: busca, Estado, Verificar tudo, Grade|Lista, Nova conexão
- Mockup: busca x248-746 (498 px); Estado x754-930; Verificar tudo x938-1064; Grade|Lista x1072-1223; Nova conexão x1231-1388; "…" x1396-1424; folga de 8 px entre todos
- App: busca x248-763 (516 px); Estado x780-955; Verificar tudo x964-1090; Grade|Lista x1099-1249; folga de 16 px (não 8) antes de Nova conexão (x1266-1397)
- Severidade: detalhe
- Código: `catalog_view.rs:545-594`
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-13: ícones dos botões maiores que no mockup
- Tela: catálogo, barra de ferramentas
- Elemento: ícones de Estado, Verificar tudo, Grade, Lista
- Mockup: ícones `s` de 14 px dentro dos botões (Estado, Verificar tudo, Grade, Lista, seta); só o "+" de Nova conexão e o "…" têm 16 px
- App: todos com 16 px (largura reservada `ICON_SIZE` = 16)
- Severidade: detalhe
- Código: `catalog_view.rs:534`, `components.rs:108`
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-14: dica "Ctrl+K" da busca mais alta e em outra posição
- Tela: catálogo, busca
- Elemento: `<kbd>Ctrl+K</kbd>`
- Mockup: 55x16, x684-739, a 6 px da borda direita do campo, y50-65
- App: caixa de 53x18 (x705-757, y53-70), 2 px mais alta
- Severidade: detalhe
- Código: `components.rs:455-482`
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-15: estrela de favorita não preenchida
- Tela: catálogo, Grade e Lista
- Elemento: estrela da conexão favorita
- Mockup: `.star.on svg { fill: currentColor }`: estrela cheia em #deb775 (linha 329)
- App: só o contorno em #deb775, vazia por dentro
- Severidade: visível
- Código: `catalog_view/grid.rs:219`, `catalog_view.rs:1565`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-16: glifo de serviços com outro desenho
- Tela: catálogo, Grade e Lista
- Elemento: glifo de serviços (3 barras)
- Mockup: 3 barras retas de 12 px de altura e larguras 3, 9 e 6 px, folga 2 px (total 22 px), sem raio; ligada = cheia #d3d9d9, desligada = só contorno #6c7171 (linhas 196-199)
- App: 3 pastilhas iguais de 8x12 com cantos arredondados (raio 2) e folga 4 px (total 32 px)
- Severidade: visível
- Código: `catalog_view.rs:2379-2395`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-17: cartões sem tela desalinhados da grade e com folga de 4 px
- Tela: catálogo em Grade, grupo Filiais / Filial 117
- Elemento: fileira de cartões baixos (sem VNC)
- Mockup: mesma grade dos cartões com tela: 226 px de largura, folga 12 px (x248-474, x486-712)
- App: primeiro cartão x249-472, segundo x477-702: folga de ~4 px e o segundo cartão não alinha com a coluna de cima (que começa em x486)
- Severidade: visível
- Código: `catalog_view/grid.rs:96-118`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-18: cartão sem tela corta o host em vez do usuário
- Tela: catálogo em Grade
- Elemento: linha 2 do cartão baixo ("Servidor da filial 117")
- Mockup: usuário encolhe com reticências e o host fica inteiro: "suport… 192.0.2.10" + ícone de salto + estado
- App: "suporte@192.0.…": o fim do host é cortado
- Severidade: visível
- Código: `catalog_view/grid.rs:256-282`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-19: cartão com tela 1 px mais alto e folga menor sob o cabeçalho do grupo
- Tela: catálogo em Grade
- Elemento: cartão e espaçamento vertical
- Mockup: cabeçalho de grupo 32 px com linha em y159, cartão começa 12 px abaixo (y172), 246 px de altura (miniatura 167 + linha 1)
- App: linha do cabeçalho em y164, cartão em y174 (folga de 9 px), 247 px de altura (miniatura 168 + linha 1)
- Severidade: detalhe
- Código: `catalog_view/grid.rs:96`, `catalog_view/grid.rs:127`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-20: ordem dos cartões dentro do grupo
- Tela: catálogo em Grade
- Elemento: cartões sem tela de Filiais / Filial 117
- Mockup: ordem do cadastro: "Servidor da filial 117", depois "Bastião filial 117" (a Grade não reordena; só a Lista usa `sortConns`)
- App: ordem alfabética: "Bastião filial 117", depois "Servidor da filial 117"
- Severidade: detalhe
- Código: `catalog_list.rs:108`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-21: cabeçalho de grupo: "Verificar estado" sem ícone e em negrito claro
- Tela: catálogo, cabeçalho de seção de grupo
- Elemento: botão "Verificar estado"
- Mockup: `.btn.ghost.sm` 129x24 em x1295-1424, ícone de atualizar 14 px + texto 12 px/500 #d3d9d9
- App: só o texto "Verificar estado", sem ícone, em semibold #f2f8f8
- Severidade: visível
- Código: `catalog_view.rs:1366` (group_check_ui)
- Captura: [cat-03-barra-ferramentas.png](auditoria-mockup/cat-03-barra-ferramentas.png)

#### CAT-22: menu de contexto da conexão: itens, ícones, atalhos e cores diferentes
- Tela: catálogo, botão direito numa conexão (Estação 301, com VNC e SSH)
- Elemento: menu de contexto
- Mockup (linha 3974): "Abrir [Enter]", "Abrir só a tela", "Abrir só o terminal", "Copiar host", separador, "Editar… [F2]", "Duplicar", "Tirar das favoritas"/"Favoritar", separador, título "MOVER PARA GRUPO" e a lista de grupos em linha com o quadrado de cor (mais "Sem grupo" tracejado), separador, "Excluir… [Delete]" em vermelho #e98b80; todo item com ícone 14 px; atalhos em `<kbd>` à direita; largura 208, peso 400
- App: "Abrir" (único com ícone, em negrito), "Editar…", "Renomear (F2)", "Duplicar", "Remover das favoritas", "Mover para ▸" (submenu), separador, "Excluir…" em cor normal; faltam "Abrir só a tela", "Abrir só o terminal" e "Copiar host"; sem `<kbd>`; sem ícones; texto em peso médio; "Renomear (F2)" não existe no mockup
- Severidade: visível
- Código: `catalog_view.rs:1742-1780`
- Captura: [cat-06-menu-conexao.png](auditoria-mockup/cat-06-menu-conexao.png)

#### CAT-23: F2 renomeia em vez de editar
- Tela: catálogo
- Elemento: atalho F2 numa conexão
- Mockup: F2 é "Editar…" (abre o editor); barra de status "F2 edita"
- App: F2 renomeia a conexão na linha; menu "Renomear (F2)"; barra de status "F2 renomeia"
- Severidade: visível
- Código: `catalog_view.rs:1760`, `locales/pt-BR/catalog.ftl:82`
- Captura: [cat-06-menu-conexao.png](auditoria-mockup/cat-06-menu-conexao.png)

#### CAT-24: menu de contexto do grupo incompleto
- Tela: lateral, botão direito num grupo (Filial 117)
- Elemento: menu de contexto do grupo
- Mockup (linha 4001): título "FILIAIS / FILIAL 117", "Abrir todas (5)", "Executar em várias…", "Abrir mural do grupo", "Verificar estado do grupo", "Credenciais padrão do grupo…", separador, "Novo subgrupo", "Renomear [F2]", "Cor…" (com quadrado 10 px), separador, "Excluir grupo…" vermelho e habilitado (leva as conexões para outro grupo); ícone em todo item; largura 238
- App: "Executar em várias…", separador, "Renomear", "Novo subgrupo", quadrado grande de cor + "Cor do grupo", "Usar a cor do tema", separador, "Excluir grupo" desabilitado (cinza); faltam o título, "Abrir todas (N)", "Abrir mural do grupo", "Verificar estado do grupo", "Credenciais padrão do grupo…"; sem ícones e sem `[F2]`
- Severidade: visível
- Código: `catalog_view.rs:836-995` (group_row_ui)
- Captura: [cat-07-menu-grupo.png](auditoria-mockup/cat-07-menu-grupo.png)

#### CAT-25: excluir grupo com conexões fica bloqueado
- Tela: lateral, menu do grupo
- Elemento: "Excluir grupo…"
- Mockup: sempre habilitado; com conexões abre a janela que pergunta para onde elas vão (`confirmDeleteGroup`, linha 4087)
- App: item "Excluir grupo" desabilitado quando o grupo tem conexões (dica "Mova ou exclua as conexões do grupo antes")
- Severidade: bloqueia
- Código: `catalog_view.rs:986-994`, `locales/pt-BR/catalog.ftl:94`
- Captura: [cat-07-menu-grupo.png](auditoria-mockup/cat-07-menu-grupo.png)

#### CAT-26: cabeçalho de seção de grupo sem menu de contexto
- Tela: catálogo em Grade, botão direito em "Filiais / Filial 117"
- Elemento: cabeçalho de seção
- Mockup: `oncontextmenu="folderMenu(...)"` no `.group-title`: abre o mesmo menu do grupo
- App: o botão direito só realça o cabeçalho; nenhum menu abre
- Severidade: visível
- Código: `catalog_view.rs:1421` (section_ui)
- Captura: (sem)

#### CAT-27: novo grupo ("+") abre campo solto no fim da árvore
- Tela: lateral, botão "+" de GRUPOS
- Elemento: campo de novo grupo
- Mockup: linha nova dentro da árvore (antes de "Sem grupo"), com quadrado de cor 10 px e campo de 28 px com dica "Nome do grupo"
- App: rótulo "Novo grupo" + campo de largura total abaixo de "Sem grupo", sem quadrado e sem dica
- Severidade: visível
- Código: `catalog_view.rs:996` (new_folder_ui)
- Captura: [cat-07-menu-grupo.png](auditoria-mockup/cat-07-menu-grupo.png)

#### CAT-28: barra de lote ancorada em vez de flutuante, com botões diferentes
- Tela: catálogo com 2 conexões selecionadas
- Elemento: barra de lote
- Mockup: pílula flutuante centrada (763x44, x455-1218, 16 px acima da barra de status), fundo #232727, borda #6c7171, raio 6; "2 selecionadas" + botões `sm` de 24 px: "Abrir 2", "Abrir no mural", "Verificar estado", "Mover para grupo", "Excluir…" (contorno e texto vermelhos #e98b80), "…" (Tags…, Favoritar), "x"
- App: faixa de largura total colada acima da barra de status; botões de 28 px: "Abrir 2" primário (fundo #88c8c9), "Mover para", "Excluir 2…" (sem vermelho), "Abrir no mural", "…", e "x" no canto direito; falta "Verificar estado"; ordem diferente; "Mover para" em vez de "Mover para grupo"
- Severidade: visível
- Código: `catalog_view.rs:1824-1872`
- Captura: [cat-08-barra-lote.png](auditoria-mockup/cat-08-barra-lote.png)

#### CAT-29: dicas da barra de status diferentes
- Tela: casca, barra de status com o catálogo
- Elemento: texto da direita
- Mockup (linha 5664): sem seleção "Ctrl+K busca ou conecta · F1 atalhos"; com uma conexão "Enter abre · F2 edita · Ctrl+K busca ou conecta · F1 atalhos"; com várias "Esc limpa a seleção · Delete exclui · F1 atalhos"; com busca "Enter abre · Esc limpa a busca · F1 atalhos"
- App: sempre "↑↓ escolhe · Enter abre · F2 renomeia · Ctrl+K busca ou conecta" (mesmo sem seleção); com várias "Enter abre todas · Del exclui · Esc limpa a seleção"; "F1 atalhos" nunca aparece
- Severidade: visível
- Código: `catalog_view.rs:271-281`, `locales/pt-BR/catalog.ftl:82-89`
- Captura: [cat-02-lateral-rodape.png](auditoria-mockup/cat-02-lateral-rodape.png)

#### CAT-30: texto da barra de status 2 px mais baixo
- Tela: casca, barra de status
- Elemento: textos
- Mockup: texto 12 px em y882-891 (centrado na faixa y877-899)
- App: texto em y884-893
- Severidade: detalhe
- Código: `main.rs:2288`
- Captura: [cat-02-lateral-rodape.png](auditoria-mockup/cat-02-lateral-rodape.png)

#### CAT-31: arrastar conexão para um grupo não move
- Tela: catálogo, arrastar cartão Estação 401 até "Filial 216" na lateral
- Elemento: arrastar e soltar
- Mockup: soltar sobre um grupo move a conexão e mostra "Estação 401 movida para Filiais / Filial 216." com Desfazer (`dropOn`/`moveTo`, linhas 2000 e 4064)
- App: o grupo ganha o contorno de alvo durante o arrasto, mas ao soltar nada acontece (contagens 2 e 2 iguais, sem aviso); repetido 2 vezes. Causa lida no código: `dnd_release_payload` do egui 0.37 consome o payload (`take_payload`); a primeira chamada (teste de recusa) esvazia e a segunda, que faria o `Move`, recebe `None`
- Severidade: bloqueia
- Código: `catalog_view.rs:1104-1116`
- Captura: [cat-10-arrastar.png](auditoria-mockup/cat-10-arrastar.png)

#### CAT-32: cartões vizinhos pulam quando um cartão mostra "Abrir"
- Tela: catálogo em Grade
- Elemento: fileira de cartões
- Mockup: passar o mouse ou selecionar só troca a borda e mostra "Abrir" dentro do cartão; os outros não se mexem
- App: com Estação 301 selecionado (ou sob o mouse), Estação 302 passa de x487 para x478 e Estação 303 de x724 para x716: a folga cai de 12 para ~4 px e a fileira deixa de alinhar com as outras; acontece em todo hover, em todos os temas
- Severidade: visível
- Código: `catalog_view/grid.rs:235` (`ui.put` do botão avança o cursor da fileira)
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png), [cat-13-temas-claro-nord.png](auditoria-mockup/cat-13-temas-claro-nord.png)

#### CAT-33: lateral volta com 180 px depois de recolher e expandir
- Tela: casca, Ctrl+B duas vezes (ou o botão de recolher)
- Elemento: largura da lateral
- Mockup: lateral sempre com 232 px ao expandir
- App: abre com 232 px; depois de recolher e expandir fica com 180 px (x0-178): "Todas as conexões" é cortado ("Todas as conexõe") encostado na contagem
- Severidade: visível
- Código: `catalog_view.rs:337-339` (`default_size(232)` com `size_range(180..=360)`)
- Captura: [cat-11-lateral-recolhida.png](auditoria-mockup/cat-11-lateral-recolhida.png)

#### CAT-34: lateral recolhida com 44 px e conteúdo diferente
- Tela: casca, lateral recolhida
- Elemento: trilho
- Mockup: 52 px; símbolo da marca (16x16 em x18 y8), botão de expandir abaixo (24x24 em y28), 4 ícones de navegação (35x28, y69-184), linha e o ícone de Configurações logo abaixo (y201)
- App: 44 px (`RAIL`); sem símbolo da marca; botão de expandir no topo; 5 ícones (há um de pasta que o mockup não tem), 3 quadrados de cor dos grupos de topo, e Configurações no pé da janela (y856)
- Severidade: visível
- Código: `catalog_view.rs:228`, `catalog_view.rs:1026-1076` (rail_ui)
- Captura: [cat-11-lateral-recolhida.png](auditoria-mockup/cat-11-lateral-recolhida.png)

#### CAT-35: a 1024 px a busca encolhe para 120 px e o "…" sai da janela
- Tela: catálogo, janela de 1024 de largura
- Elemento: barra de ferramentas
- Mockup: entra no modo compacto: busca com 421 px e botões só com ícone (Estado mostra só "todos" em 128 px, Verificar 28, Grade|Lista 63, "+" com seta 52, "…" 28), tudo dentro da margem de 16 px
- App: botões continuam com rótulo; a busca cai para ~120 px ("Bu…" + Ctrl+K) e o botão "…" fica cortado na borda direita da janela (x1016-1024)
- Severidade: visível
- Código: `catalog_view.rs:506` (`compact` só abaixo de 520 de largura útil) e `:553`
- Captura: [cat-12-largura-1024-720.png](auditoria-mockup/cat-12-largura-1024-720.png)

#### CAT-36: a 720 px "Estado: t…" com reticências
- Tela: catálogo, janela de 720 de largura
- Elemento: botão de filtro de estado no modo compacto
- Mockup: some o rótulo "Estado:" e fica só o valor "todos" (128 px), inteiro
- App: "Estado: t…" cortado com reticências; "+" sem a seta dividida
- Severidade: visível
- Código: `catalog_view.rs:1300` (state_filter_ui), `STATE_FILTER_COMPACT`
- Captura: [cat-12-largura-1024-720.png](auditoria-mockup/cat-12-largura-1024-720.png)

#### CAT-37: janela de atalhos (F1) não existe
- Tela: catálogo, tecla F1
- Elemento: janela "Atalhos de teclado"
- Mockup: F1 abre diálogo de 760 px "Atalhos de teclado" com rodapé "Sobre o shellview" e "Mudar os atalhos…" (linha 1929; no HTML o corpo do diálogo está vazio, a tabela `shortcutTable` não é chamada)
- App: F1 não faz nada; não há ação de ajuda em `shortcuts.rs` nem diálogo
- Severidade: bloqueia
- Código: `shortcuts.rs` (sem ação Help), `main.rs`
- Captura: (sem)

#### CAT-38: Lista sem o botão "Abrir" na linha
- Tela: catálogo em Lista, linha selecionada ou sob o mouse
- Elemento: coluna de ação
- Mockup: última coluna de 88 px com botão `sm` "Abrir" (46x24, x1374-1420) visível no hover e na linha selecionada; "Ir para a aba" se já aberta
- App: não há coluna de ação nem botão; "Último acesso" ocupa a borda direita
- Severidade: visível
- Código: `catalog_view.rs:2198-2230` (columns), `catalog_view.rs:1498` (row_ui)
- Captura: [cat-14-lista.png](auditoria-mockup/cat-14-lista.png)

#### CAT-39: colunas da Lista em posições e larguras diferentes
- Tela: catálogo em Lista (1440)
- Elemento: colunas
- Mockup: grade `24 24 1.2fr 1.6fr 1fr(Estado, mín. 128) .7fr(Tags) 80 92 88` com folga de 8 px: Nome x316, Host x536, Estado x827, Tags x1012, Serviços x1144, Último acesso até x1324
- App: sem folga entre colunas, Estado fixo em 128, Serviços 72, sem a coluna de 88: Nome x300, Host x587, Estado x969, Tags x1097, Serviços x1264, Último acesso até x1420
- Severidade: visível
- Código: `catalog_view.rs:2198-2230`
- Captura: [cat-14-lista.png](auditoria-mockup/cat-14-lista.png)

#### CAT-40: cabeçalho da Lista em negrito e sem o "i" de Serviços
- Tela: catálogo em Lista
- Elemento: cabeçalhos de coluna
- Mockup: 12 px/500 #a6acac; "Serviços" é botão com ícone de informação que abre a legenda das três barras (`svcLegendMenu`, linha 1721); seta de ordenação em ícone de 12 px
- App: 12 px semibold; "Serviços" sem ícone e sem legenda; seta como caractere "↑"
- Severidade: detalhe
- Código: `catalog_view.rs:1263-1272`
- Captura: [cat-14-lista.png](auditoria-mockup/cat-14-lista.png)

#### CAT-41: linha da Lista: ícone de observações, salto, "nunca aberta" e cores
- Tela: catálogo em Lista
- Elemento: células da linha
- Mockup: ícone "i" ao lado do nome quando há observações (Estação 301); "via bastiao-filial117" (rótulo do salto); "nunca aberta" quando não há acesso; Tags em #a6acac separadas por 6 px; Último acesso em #a6acac
- App: sem ícone de observações (Estação 301 tem `notes` no catálogo de teste); "via 192.0.2.5" (host do salto); "—" em vez de "nunca aberta"; Último acesso em #d3d9d9
- Severidade: detalhe
- Código: `catalog_view.rs:1498-1676`, `catalog_view.rs:2413` (last_used)
- Captura: [cat-14-lista.png](auditoria-mockup/cat-14-lista.png)

#### CAT-42: linha selecionada mostra caixa marcada
- Tela: catálogo em Lista, uma linha selecionada
- Elemento: caixa de seleção da linha
- Mockup: a caixa só aparece no hover, no foco ou com 2+ selecionadas (`.picking`)
- App: a linha selecionada fica com a caixa marcada (verde-água) sempre visível
- Severidade: detalhe
- Código: `catalog_view.rs:2243` (checkbox)
- Captura: [cat-14-lista.png](auditoria-mockup/cat-14-lista.png)

#### CAT-43: coluna Grupo (Recentes) sem quadrado de cor
- Tela: catálogo em Lista, filtro Recentes
- Elemento: célula Grupo
- Mockup: quadrado de cor de 10 px + rótulo em 12 px ("Filiais / Filial 117")
- App: só o rótulo em 13 px, sem quadrado
- Severidade: detalhe
- Código: `catalog_view.rs:1498-1676`
- Captura: (sem)

#### CAT-44: termos da busca não viram etiquetas ao lado do título
- Tela: catálogo, busca "estacao #touch"
- Elemento: `#terms`
- Mockup: ao lado da contagem, uma etiqueta por termo (24 px de altura, fundo #213738, borda #52aaab, fonte mono 12): "estacao x" e "tag touch x", cada uma com botão de tirar o termo (linha 1141)
- App: nenhuma etiqueta; só "2 de 16"
- Severidade: visível
- Código: `catalog_view.rs:316` (show)
- Captura: [cat-09-busca.png](auditoria-mockup/cat-09-busca.png)

#### CAT-45: linha "Conectar a … sem salvar" com outro desenho
- Tela: catálogo, busca "root@10.0.0.9"
- Elemento: linha de conexão rápida
- Mockup: 36 px de altura, 8 px abaixo do título, borda 1 px #52aaab quando selecionada, raio 4; host em mono negrito; à direita "nada daqui é salvo" e `<kbd>Enter</kbd>`
- App: linha de ~30 px sem borda de destaque; host na mesma fonte do texto; à direita o texto corrido "nada daqui é salvo · Enter", sem `<kbd>`; ícone do raio em verde-água (mockup #f2f8f8)
- Severidade: visível
- Código: `catalog_view.rs:1120-1168` (quick_row_ui)
- Captura: [cat-09-busca.png](auditoria-mockup/cat-09-busca.png)

#### CAT-46: estados vazios com título pequeno e textos diferentes
- Tela: catálogo vazio, busca sem resultado, conexão rápida sem resultado
- Elemento: mensagem central (`.empty`)
- Mockup: título 16 px/600 a 64 px do topo do corpo (y184), texto 13 px #d3d9d9 quebrado em 440 px; catálogo vazio: "Cadastre a primeira máquina ou traga as que já estão no seu ~/.ssh/config." com dois botões padrão; conexão rápida: "…bate com "x". Para guardar depois de entrar, use "Salvar no catálogo" no cabeçalho da sessão."; contagem "0 conexões"
- App: título em 13 px; texto em #a6acac numa linha só; catálogo vazio: "Cadastre a primeira máquina ou importe um catálogo exportado." e "Nova conexão" como botão primário; conexão rápida sem a segunda frase; contagem "nenhuma conexão"; a lateral ganha "Nenhum grupo ainda."
- Severidade: visível
- Código: `catalog_view.rs:1171-1216` (empty_ui), `locales/pt-BR/catalog.ftl:44-48`
- Captura: [cat-09-busca.png](auditoria-mockup/cat-09-busca.png)

#### CAT-47: título de grupo sem tamanho de título nem "/" apagada
- Tela: catálogo filtrado por grupo (Filiais / Filial 117)
- Elemento: título com caminho
- Mockup: quadrado 10 px + "Filiais / Filial 117" em 16 px/600, com a barra em #a6acac
- App: quadrado + "Filiais / Filial 117" em 13 px, barra na cor do texto
- Severidade: visível
- Código: `catalog_view.rs:316` (show)
- Captura: (sem)

#### CAT-48: aviso de exclusão azul em vez de verde
- Tela: barra de status depois de excluir uma conexão
- Elemento: notificação "Estação 302 excluída. Desfazer"
- Mockup: tipo `ok`: faixa esquerda de 2 px #61b475 e ícone de visto verde; "Desfazer" 12 px/500
- App: tipo informação: faixa #55a6e6 e ícone "i" azul; "Desfazer" em semibold
- Severidade: detalhe
- Código: `main.rs` (push de `NoticeKind::Info` na exclusão), `components.rs:640`
- Captura: (sem)

#### CAT-49: Esc com menu aberto também limpa a seleção
- Tela: catálogo, 2 selecionadas, menu "Mover para" aberto, Esc
- Elemento: tecla Esc
- Mockup: o primeiro Esc só fecha o menu; a seleção e a barra de lote ficam
- App: o menu fecha e a seleção múltipla é desfeita no mesmo Esc (a barra de lote some)
- Severidade: visível
- Código: `catalog_view.rs:1957`
- Captura: (sem)

#### CAT-50: menus do lote: "Mover para" e "…" diferentes
- Tela: catálogo, barra de lote
- Elemento: menus da barra de lote e botão direito na seleção
- Mockup: Mover: título "MOVER 2 PARA", grupos com quadrado de cor, separador, "Sem grupo" tracejado por último; "…": "Tags…" e "Favoritar" (ou "Tirar das favoritas"), com ícones; botão direito na seleção abre o mesmo menu de mover
- App: Mover: sem título e sem quadrados, "Sem grupo" primeiro; "…": "Favoritar" e "Remover das favoritas" juntos, sem ícones, sem "Tags…" (não há edição de tags em lote); botão direito na seleção abre "Abrir 2, Abrir no mural, Mover para ▸, Favoritar, Remover das favoritas, Excluir 2…"
- Severidade: visível
- Código: `catalog_view.rs:1784-1810`, `:1852-1859`, `:2185`
- Captura: [cat-08-barra-lote.png](auditoria-mockup/cat-08-barra-lote.png)

#### CAT-51: menu "Estado: todos" sem pontos de cor e com contagem solta (já registrado)
- Tela: catálogo, menu do filtro de estado
- Elemento: itens do menu
- Mockup: título "MOSTRAR" 11 px/600 maiúsculo; cada estado com ponto de cor (verde, amarelo, vermelho, vazado) e contagem em mono #a6acac alinhada à direita; texto peso 400; largura 208
- App: "Mostrar" em texto comum; sem pontos; contagem em negrito logo depois do nome; caixas de marcação em vez do visto/quadrado de 14 px
- Severidade: visível
- Código: `catalog_view.rs:1300-1364`
- Captura: [cat-05-menus-barra.png](auditoria-mockup/cat-05-menus-barra.png)

#### CAT-52: renomear grupo troca a linha inteira pelo campo
- Tela: lateral, Renomear num grupo
- Elemento: campo de renomear
- Mockup: o quadrado de cor fica; campo de 24 px (x66-215) com o texto todo selecionado
- App: o quadrado some; campo de 28 px com contorno de foco ocupando a linha; texto não selecionado (digitar "X" deu "Filial 204X")
- Severidade: detalhe
- Código: `catalog_view.rs:836-870`
- Captura: [cat-07-menu-grupo.png](auditoria-mockup/cat-07-menu-grupo.png)

#### CAT-53: F2 num grupo da lateral não renomeia
- Tela: lateral, grupo Filial 204 clicado, tecla F2
- Elemento: atalho F2
- Mockup: F2 na linha do grupo em foco começa a renomear (`treeKey`, linha 1416)
- App: nada acontece; a linha só mostra o contorno de foco (renomear só pelo menu)
- Severidade: visível
- Código: `catalog_view.rs:1899` (keys)
- Captura: (sem)

#### CAT-54: "Cor…" do grupo não abre a janela de cor
- Tela: lateral, menu do grupo
- Elemento: cor do grupo
- Mockup: "Cor…" abre a janela "Cor de Filiais / Filial 204" (480x529): área de saturação e brilho, faixa de matiz, Hex e R/G/B, Sugestões, tabela "Onde a cor aparece" com contraste, "Cancelar" e "Usar esta cor" (linha 5291)
- App: o item é um quadrado de cor do egui (`color_edit_button_srgb`) + rótulo "Cor do grupo" e o item "Usar a cor do tema"; ao clicar no quadrado o menu fechou e nenhum seletor ficou na tela (1 tentativa por xdotool); a janela do mockup não existe
- Severidade: visível
- Código: `catalog_view.rs:975-984`
- Captura: [cat-07-menu-grupo.png](auditoria-mockup/cat-07-menu-grupo.png)

#### CAT-55: abrir conexão "Fora do ar" não avisa
- Tela: catálogo, Enter em Estação 301 marcado "Fora do ar"
- Elemento: aviso antes de abrir
- Mockup: janela "Estação 501 estava fora do ar" com "Cancelar", "Verificar de novo" e "Tentar mesmo assim" (linha 1306)
- App: abre a aba e tenta conectar direto
- Severidade: visível
- Código: `main.rs` (ação Open)
- Captura: (sem)

#### CAT-56: barra de status sem "Mostrar o que é novo" e sem "F1 atalhos"
- Tela: casca, barra de status
- Elemento: botões da direita
- Mockup: botão fantasma "Mostrar o que é novo" (140x24, x1288-1428) e, havendo atualização, "Versão 0.2.0 disponível"; as dicas ficam à esquerda deles (terminam em x1104)
- App: nenhum botão; as dicas vão até x1427
- Severidade: visível
- Código: `main.rs:2288` (status_bar)
- Captura: [cat-02-lateral-rodape.png](auditoria-mockup/cat-02-lateral-rodape.png)

#### CAT-57: dicas de hover resumidas
- Tela: catálogo em Grade
- Elemento: tooltips
- Mockup: cartão "Bastião filial 117 · 192.0.2.5 · terminal e arquivos, sem tela · último acesso há 2 dias"; glifo de serviços com dica própria "Serviços, na ordem das barras: SFTP sim, VNC não, SSH sim"; filtro "Filtrar por estado: todos"
- App: cartão "… · terminal e arquivos, sem tela · há 2 dias" (sem "último acesso"); sobre o glifo aparece a dica do cartão; filtro "Filtrar por estado"
- Severidade: detalhe
- Código: `catalog_view/grid.rs:127` (tile_ui), `locales/pt-BR/catalog.ftl:361`
- Captura: (sem)

#### CAT-58: texto "Sem imagem guardada" sem margem lateral
- Tela: catálogo em Grade, cartão sem imagem
- Elemento: aviso da miniatura
- Mockup: 12 px de margem; "A tela é guardada ao fechar a / sessão" quebra em duas linhas
- App: "A tela é guardada ao fechar a sessão" numa linha que vai de ~7 px a ~7 px das bordas do cartão
- Severidade: detalhe
- Código: `catalog_view/grid.rs:160-200`
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-59: estado do cartão em cor mais clara
- Tela: catálogo em Grade
- Elemento: texto do estado na linha 2 do cartão ("Fora do ar")
- Mockup: linha 2 em #a6acac (12 px), só o host em #d3d9d9
- App: texto do estado em cor clara (#d3d9d9 na captura), igual ao host
- Severidade: detalhe
- Código: `catalog_view.rs:2300` (state_cell)
- Captura: [cat-04-cartoes.png](auditoria-mockup/cat-04-cartoes.png)

#### CAT-60: ícones da navegação e "+" maiores
- Tela: casca, lateral
- Elemento: ícones de Favoritas/Recentes/Fora do ar e "+" de GRUPOS
- Mockup: desenho de 12 px dentro da caixa de 16 (estrela x18-29); "+" com 10 px
- App: desenho de 14 px (estrela x17-30); "+" com 12 px
- Severidade: detalhe
- Código: `icons.rs`, `catalog_view.rs:2489` (side_row)
- Captura: [cat-01-casca-topo.png](auditoria-mockup/cat-01-casca-topo.png)

### Fora da área
- Aba de sessão que falhou ("Estação 301 falhou"): `Ctrl+W` enviado por xdotool não fechou a aba; fechou pelo botão "Fechar a aba". Conferir com teclado real.
- Grupos de equipe ("Equipe: Suporte N2", "Equipe: Infra") aparecem na lateral do mockup; não havia equipe no catálogo de teste para comparar.

### Conferido e igual
- Cores dos temas escuro, claro, Nord, alto contraste e Dracula: fundo, lateral, item selecionado, linha da aba, cartão, borda, barra de status, botão e botão primário idênticos ao mockup (amostrados por pixel).
- Aba Catálogo: ícone, texto 13 px/600, linha de 2 px #52aaab, largura 95-96 px.
- Itens da lateral: 215x28, passo de 29 px, fundo do selecionado #213738, contagens em mono 12 px, recuo da árvore, quadrados de 10 px.
- Campo de busca: 28 px, ícone, dica "Buscar nome, host ou #tag, ou conectar a usuario@host", botão de limpar, contagem "2 de 16".
- Botão "Estado: todos" com 176 px; "Grade|Lista" com 151 px e sublinhado no escolhido.
- Verificação em andamento: "Verificar tudo" tracejado e apagado, ponto amarelo, "Verificando 0 de 16, até 8 por vez", "Cancelar"; depois "Verificado às HH:MM, de novo a cada 5 min".
- Cabeçalho de grupo: seta, quadrado, nome 13 px/600, contagem mono, resumo de estado; recolher a seção.
- Cartão: largura 226, miniatura 4:3, linhas de 32/24/20 px, borda de seleção de 2 px na cor de destaque, botão "Abrir" no hover.
- Janelas de exclusão (uma e várias): título, texto, lista em mono, "Cancelar" com foco, "Excluir" em vermelho, 420 px.
- Teclado: Ctrl+K foca a busca, setas andam na grade, Ctrl+A seleciona todas, Esc limpa, Ctrl+B recolhe a lateral, Enter abre, Delete pede confirmação, Ctrl+Z desfaz a exclusão.
- Alvo de soltura na lateral com contorno de destaque durante o arrasto.
- Notificação: faixa de 23 px com borda esquerda, some depois de alguns segundos, esconde as dicas da direita.

### Não verificado
- Miniatura com imagem e a linha "imagem de hoje 08:02": não havia captura VNC guardada no catálogo de teste (só o estado "sem imagem guardada").
- Paleta de cores de grupo por tema (alto contraste e Dracula trocam as cores no mockup): o catálogo de teste grava as cores em hex fixo, então o app mostrou as mesmas do tema escuro.
- "Ir para a aba" e estados "Sessão aberta"/"Reconectando"/"Não conectou" no cartão: exigem sessão aberta (fora do escopo).
- Estado pressionado dos botões e pulso do ponto "Verificando": não capturáveis em imagem parada.
- Menu "+" do mockup: o "+" só cria grupo (não há menu); comparado como novo grupo (CAT-27).
- Excluir grupo com mover conexões (janela "Excluir e mover 5"): no app o item fica desligado (CAT-25), então a janela não pôde ser aberta.
- Foco do teclado ao abrir menus e Tab entre controles: não testado.
- Ctrl+N e seletor de arquivo de importar/exportar: abrem telas de outros agentes ou janelas do sistema.

## SES: Sessão SSH, SFTP e VNC

App em Xvfb 1440x900, tema Escuro, conexões "Docker completo" (SSH 127.0.0.1:2222 + VNC direto em 127.0.0.1:5920) e "Estação 301" (192.0.2.31, não responde). Mockup `docs/mockup/shellview.html` no Chrome 1440x900, sessão `est301`. Código em `crates/shellview/src/`.

### Abas de sessão

#### SES-01: aba sem menu de contexto
- Tela: barra de abas, clique direito numa aba de sessão
- Elemento: menu da aba
- Mockup: menu 211x186 com cabeçalho com o nome (11px/600), "Reconectar", "Duplicar a sessão", "Abrir em nova janela", separador, "Fechar a aba" com `Ctrl+W` à direita, "Fechar as outras" (`tabMenu`, l. 2542); em conexão rápida também "Salvar no catálogo…"
- App: clique direito não abre nada
- Severidade: visível (já registrado: ROADMAP l. 88, "menu de contexto da aba")
- Código: `main.rs:2479` (`tab_bar`), `tabs.rs`
- Captura: [ses-01-aba-menu.png](auditoria-mockup/ses-01-aba-menu.png)

#### SES-02: aba que não conectou usa ponto vermelho em vez do triângulo
- Tela: barra de abas, sessão em falha
- Elemento: marca de estado da aba
- Mockup: ícone `alert` 12x12 em `--danger` (#e98b80) (`stateMark('fail')`, l. 1556)
- App: ponto redondo de 8px vermelho, igual aos outros estados
- Severidade: visível
- Código: `main.rs:2441` (`tab_state`), `tabs.rs`
- Captura: [ses-06-falha.png](auditoria-mockup/ses-06-falha.png)

#### SES-03: arrastar abas, "Abrir em nova janela" e aba "em outra janela" não existem
- Tela: barra de abas
- Elemento: reordenar por arrasto (`tabDragStart`), destacar (`detach`, l. 2101), marca `.elsewhere`
- Mockup: aba é `draggable`, solta antes/depois de outra; menu destaca a sessão em janela própria
- App: arrastar a aba não faz nada (sem menu, não há como destacar)
- Severidade: visível (já registrado: ROADMAP l. 88 "arrastar abas"; HANDOFF "Restos da F4", sessão em outra janela)
- Código: `main.rs:2479`

#### SES-04: botão da lateral antes das abas fica 3 a 4 px acima e à esquerda
- Tela: sessão, barra de abas
- Elemento: botão "Lateral do catálogo"
- Mockup: botão 24x24 em x=4 y=6, ícone centrado em (16,18)
- App: ícone centrado em cerca de (12,14); a aba Catálogo começa em x=29 e mede 88 px (mockup x=32, 94 px), título em x=58 (mockup x=66)
- Severidade: detalhe
- Código: `main.rs:2455` (`tab_bar_panel`)
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

### Tela "conectando" e falha

#### SES-05: tela "conectando" sem cabeçalho da sessão e sem a lista de etapas
- Tela: aba recém-aberta, antes de conectar
- Elemento: `connectingHtml` (l. 2472)
- Mockup: cabeçalho da sessão já visível (ponto amarelo pulsando, "Conectando", nome, `usuario@host:porta`, (i), grupo, chips, alternador de colunas, Desconectar), colunas por baixo e, no centro, caixa de 520 px com a lista `.steplist` (linha de 36 px com borda #373b3b raio 4: spinner 14 px, "Estação 302 `192.0.2.32:22`", "conectando…" à direita; com salto, duas linhas Salto/Destino com "conectado/aguardando") e "Cancelar" alinhado à esquerda embaixo
- App: tela vazia só com spinner de ~26 px, o texto "Conectando a Estação 301…" e "Cancelar" centrados em y=330..406; nenhum cabeçalho, nenhuma etapa, nenhum endereço
- Severidade: visível (etapas Salto/Destino já registradas: HANDOFF "Restos da F3")
- Código: `main.rs:2148` (`session_tab_ui`), texto `app-connecting` em `locales/pt-BR/app.ftl:44`
- Captura: [ses-05-conectando.png](auditoria-mockup/ses-05-conectando.png)

#### SES-06: tela de falha: cabeçalho pobre, passo e textos diferentes
- Tela: aba que não conectou (Estação 301, tempo esgotado)
- Elemento: cabeçalho e caixa `.failscreen` (l. 2480)
- Mockup: cabeçalho com triângulo + "Não conectou", nome, `ops@host:22`, (i), grupo, chips, alternador de colunas desabilitado (riscado), botão de layout e "Fechar a aba"; caixa de 520 px centrada na altura (y=328..624 de 76..876); linha do passo de 36 px "Destino `192.0.2.33:22`" com "tempo esgotado em 10 s" à direita; texto "O host não respondeu em 10 s. Confira se a máquina está ligada, o endereço e se a rede deixa passar a porta 22."
- App: cabeçalho só com ponto vermelho + "falhou" (minúsculo, cinza), nome em 16 px e "Fechar a aba"; sem `usuario@host`, sem chips, sem alternador; caixa em y=285..512 (centro em 398, não 476); passo de 48 px "Conexão a Estação 301" com "às 16:16:34"; caixa da causa com 45 px para uma linha (mockup 34); texto "O host não respondeu a tempo. Confira se a máquina está ligada, o endereço e se a rede deixa passar a porta." (sem os segundos e sem o número da porta)
- Severidade: visível
- Código: `main.rs:2970` (`failure_ui`), `failure.rs`, `locales/pt-BR/app.ftl:131-152`
- Captura: [ses-06-falha.png](auditoria-mockup/ses-06-falha.png)

#### SES-07: barra de status perde as dicas na falha e nunca mostra "F1 atalhos"
- Tela: barra de status com sessão ativa
- Elemento: dicas à direita
- Mockup: "Ctrl direito libera o teclado · Ctrl+B lateral · F6 troca de coluna · F1 atalhos" (sem a parte do Ctrl direito quando a coluna VNC não está à mostra); na aba em falha continua "Ctrl+B lateral · F6 troca de coluna · F1 atalhos"
- App: "Ctrl direito libera o teclado · Ctrl+B lateral · F6 troca de coluna", sem "· F1 atalhos"; com a coluna VNC minimizada continua dizendo "Ctrl direito libera o teclado"; na aba em falha ou conectando a direita fica vazia
- Severidade: detalhe
- Código: `main.rs:2288` (`status_bar`), `locales/pt-BR/app.ftl:102-103`
- Captura: [ses-06-falha.png](auditoria-mockup/ses-06-falha.png)

#### SES-08: abrir conexão "Fora do ar" não pergunta nada
- Tela: catálogo, duplo clique em conexão marcada "Fora do ar"
- Elemento: `downPrompt` (l. 1306)
- Mockup: janela "Estação 301 estava fora do ar" com "Na verificação das HH:MM, a porta 22 de `host` não respondeu. A conexão deve esperar 10 s e falhar." e botões "Cancelar" (foco, à esquerda), "Verificar de novo", "Tentar mesmo assim" (primário)
- App: abre a aba direto e espera o tempo esgotar (Estação 301 estava "Fora do ar" na grade)
- Severidade: visível
- Código: `main.rs:575` (`open_connection`)

### Cabeçalho da sessão

#### SES-09: estado em minúsculas e cinza
- Tela: cabeçalho da sessão
- Elemento: `.state`
- Mockup: "Conectada" / "Conectando" / "Reconectando" / "Não conectou" / "Desconectada", 12 px, cor `--text` #d3d9d9, texto a 6 px do ponto (ponto x=12..20, texto x=26)
- App: "conectada", "reconectando", "falhou" em minúsculas, cor fraca (#a6acac), texto a 12 px do ponto (x=32)
- Severidade: visível
- Código: `main.rs:3115-3119`, `locales/pt-BR/app.ftl:150-152`
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

#### SES-10: nome da sessão em 16 px em vez de 14 px
- Tela: cabeçalho da sessão
- Elemento: `h1`
- Mockup: 14px/600 (`.session-head h1`, l. 440); "Estação 301" mede 56 px; `usuario@host` começa 8 px depois
- App: `TEXT_SECTION` = 16 px, peso médio; "Docker completo" mede ~130 px (107 px a 13 px na aba); `usuario@host` começa 13 px depois
- Severidade: visível
- Código: `main.rs:3122`, `style.rs:45`
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

#### SES-11: falta o botão (i) de informações da conexão
- Tela: cabeçalho da sessão
- Elemento: botão `info` 24x24 depois do endereço e o painel `sessionInfo` (l. 2556)
- Mockup: abre caixa com Host, Portas, Usuário, Autenticação, Encaminhamentos, Credencial, Salto, Grupo, Tags, Último acesso, Tela e Observações, mais "Editar a conexão…" com o atalho
- App: não existe botão nem painel; as observações da conexão não aparecem em lugar nenhum da sessão
- Severidade: visível
- Código: `main.rs:3102` (`session_head`)
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

#### SES-12: falta o grupo no cabeçalho
- Tela: cabeçalho da sessão
- Elemento: `.meta-i` com quadrado da cor do grupo + "Filiais / Filial 117" (ou "Sem grupo" tracejado; "· somente leitura" em equipe)
- Mockup: 12 px, cor fraca, entre o (i) e os chips
- App: não mostra o grupo ("Docker completo" está em Servidores / Docker)
- Severidade: visível
- Código: `main.rs:3102`
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

#### SES-13: chip Portas em negrito claro
- Tela: cabeçalho da sessão
- Elemento: botão "Portas" / "Portas · 1 ativa"
- Mockup: `.btn.meta-i`, 12px/500 em `--text-weak` #a6acac, ícone `plug` de 12 px; clareia só no hover
- App: texto branco forte em negrito, ícone de 14 px; destoa do chip vizinho "VNC direto, sem cifra"
- Severidade: detalhe
- Código: `main.rs:3173-3176`
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

#### SES-14: botão de layout abre as Configurações do app
- Tela: cabeçalho da sessão, botão com ícone de controles deslizantes
- Elemento: `sessionOptions` (l. 2621)
- Mockup: botão 28x28 com fundo #2b3030 e borda #373b3b; abre menu "Layout": "Usar este layout como padrão", "Fixar layout desta conexão" (caixa de marcar), "Voltar ao layout padrão", separador, "Informações da conexão"
- App: botão sem fundo nem borda (fantasma), dica "Configurações"; o clique abre a janela de Configurações do app. Não há como fixar o layout da conexão nem voltar ao padrão
- Severidade: visível
- Código: `main.rs:3188` (`icon_button(ui, Icon::Sliders, t!("app-settings"))`), `main.rs:2249`
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

#### SES-15: alternador SFTP/VNC/SSH com divisórias vazando e 8 px deslocado
- Tela: cabeçalho da sessão
- Elemento: `.colsw`
- Mockup: x=1129..1275 (146x28), letras 12px/600, a 12 px do botão de layout
- App: x=1139..1280; as duas divisórias verticais passam 2 px acima da borda superior do controle; letras maiores (13 px)
- Severidade: detalhe
- Código: `components.rs` (`column_switch`)
- Captura: [ses-02-cabecalho.png](auditoria-mockup/ses-02-cabecalho.png)

### Colunas: barra comum

#### SES-16: falta o botão maximizar em todas as colunas
- Tela: sessão, barra de cada coluna (SFTP, VNC, SSH)
- Elemento: botão `maximize`/`minimize` antes do minimizar (`colHead`, l. 2817) e duplo clique na barra
- Mockup: botão 24x24 "Maximizar a coluna X (duplo clique na barra)"; maximizar minimiza as outras e restaurar volta ao que havia
- App: só o minimizar; duplo clique na barra não faz nada
- Severidade: visível
- Código: `main.rs:3232` (`column_bar`)
- Captura: [ses-03-barras-colunas.png](auditoria-mockup/ses-03-barras-colunas.png)

#### SES-17: ícones das barras maiores e mais claros que no mockup
- Tela: barras das colunas
- Elemento: ícones dos botões fantasma
- Mockup: ícones de 12 px (`icon(..., 's')`) em #d3d9d9, traço fino
- App: ícones de ~16 px, brancos e de traço mais grosso (seta, atualizar, enviar, "…", olho, teclado)
- Severidade: detalhe
- Código: `components.rs` (`icon_button`)
- Captura: [ses-03-barras-colunas.png](auditoria-mockup/ses-03-barras-colunas.png)

#### SES-18: barras das colunas não recolhem para o menu "…" quando falta espaço
- Tela: sessão, colunas estreitas (SSH com 420 px, o padrão)
- Elemento: `fitBar` / `ovBtn` (l. 2865): rótulos viram ícones (`data-compact`) e o que não cabe vai para o botão "…"
- Mockup: na SSH de 420 px mostra abas, "+", ícone Comandos, ícone Em várias, "…" (com Log e Buscar), maximizar, minimizar, tudo sem sobrepor
- App: nada recolhe; ver SES-30
- Severidade: visível
- Código: `main.rs:3232`, `terminal/mod.rs:431-513`
- Captura: [ses-03-barras-colunas.png](auditoria-mockup/ses-03-barras-colunas.png)

#### SES-19: rolar a sessão empilhada pinta as barras das colunas por cima das abas
- Tela: sessão em 720 (ou 1024) de largura, colunas empilhadas, roda do mouse para baixo
- Elemento: barra de coluna dentro da área rolável
- Mockup: só a área `.columns` rola; abas e cabeçalho ficam intactos
- App: a barra "VNC  Ajustar  1:1" e os botões da direita sobem e são desenhados em y=0, por cima da barra de abas (e passam por trás do cabeçalho); o recorte da barra ignora o recorte da área rolável
- Severidade: bloqueia
- Código: `main.rs:3261` (`ui.set_clip_rect(rect)` em `column_bar`), `main.rs:2676` (`ScrollArea` da pilha)
- Captura: [ses-14-rolagem-sobre-abas.png](auditoria-mockup/ses-14-rolagem-sobre-abas.png)

#### SES-20: cabeçalho em 720 px sobrepõe os chips aos botões
- Tela: sessão com VNC em 720 px de largura
- Elemento: cabeçalho
- Mockup: o que não cabe (grupo, salto, VNC, Portas) some e vai para o botão "…" 28x28 ao lado do botão de layout (`fitBar`, `data-ov`); em 720 ficam estado, nome, endereço, (i), alternador, layout, "…" e Desconectar; em 1024 só o grupo vai para o "…"
- App: nada recolhe: "VNC direto, sem cifra" é cortado atrás do alternador e "Portas · 1 ativa" é desenhado por cima do botão de layout e de "Desconectar" (textos misturados)
- Severidade: visível
- Código: `main.rs:3102-3210` (`session_head`, sem medição de sobra)
- Captura: [ses-13-largura-720.png](auditoria-mockup/ses-13-largura-720.png)

### Coluna SFTP

#### SES-21: árvore de arquivos no desenho antigo
- Tela: coluna SFTP conectada
- Elemento: `.ftree` (`ftreeHtml`, l. 3068)
- Mockup: árvore a partir de `/` com a pasta atual aberta; cabeçalho de 24 px "Nome ↑ | Tamanho" clicável para ordenar; linhas de 24 px, 12 px, recuo de 14 px por nível, seta `>`/`v` de 12 px, ícone de pasta ou arquivo, nome, colunas à direita em mono (Tamanho por padrão); seleção = fundo #213738 na linha inteira
- App: lista só da pasta do caminho; sem cabeçalho de colunas nem ordenação; linhas de 34 px em 13 px; triângulo branco padrão do egui cortado na borda esquerda (x=0); sem ícone de pasta/arquivo; à direita "19 B  2026-12-01 19:12" (tamanho e data juntos, em Inter); seleção = caixa com borda verde-água e texto verde-água que encosta na borda direita da coluna
- Severidade: visível
- Código: `sftp/mod.rs:631-712` (`rows`, `row`)
- Captura: [ses-07-sftp.png](auditoria-mockup/ses-07-sftp.png)

#### SES-22: campo do caminho com fonte e altura diferentes
- Tela: coluna SFTP
- Elemento: `.path input`
- Mockup: 264x24, JetBrains Mono 12 px, área de 40 px
- App: ~28 px de altura, Inter 13 px
- Severidade: detalhe
- Código: `sftp/mod.rs:615` (`path_bar`)
- Captura: [ses-07-sftp.png](auditoria-mockup/ses-07-sftp.png)

#### SES-23: menu "…" do SFTP sem ícones, sem "Colunas" e com textos diferentes
- Tela: coluna SFTP, botão "…"
- Elemento: `sftpMenu` (l. 3019)
- Mockup: "+ Nova pasta em ops", separador, caixa "Mostrar arquivos ocultos", caixa "Seguir a pasta do terminal", cabeçalho "Colunas" e uma caixa por coluna (Tamanho, Modificado, Permissões, Dono…), todos com ícone de 12 px
- App: "Criar pasta" (botão padrão), caixa de marcar padrão do egui "Mostrar arquivos ocultos", "✓ Seguir a pasta do terminal" já marcado; não há "Colunas"; nenhum ícone
- Severidade: visível
- Código: `sftp/mod.rs:576-597`

#### SES-24: menus de arquivo e de pasta sem cabeçalho, ícones, atalho e "Baixar para…"
- Tela: clique direito num item da árvore
- Elemento: `fsMenu` (l. 4029)
- Mockup: cabeçalho com o nome (11px/600), itens de 28 px com ícone: pasta = "Abrir como raiz", "Enviar para esta pasta…", "Nova pasta…", "Baixar em ~/Downloads", "Baixar para…", "Renomear" com `F2` à direita, "Permissões e dono…", "Copiar caminho", separador, "Excluir…" em vermelho; arquivo compactado mostra a nota "Compactado ou grande: baixe para abrir."
- App: botões padrão sem ícone nem cabeçalho; "Baixar" (sem o destino, sem "Baixar para…"); "Renomear…" sem `F2`; "Atualizar" a mais na pasta; "Excluir…" em cor normal; separadores em outras posições
- Severidade: visível
- Código: `sftp/mod.rs:715-770`
- Captura: [ses-07-sftp.png](auditoria-mockup/ses-07-sftp.png) (lista), sem captura do menu

#### SES-25: janelas do SFTP (nova pasta, renomear, enviar, excluir, permissões) fora da moldura de diálogo
- Tela: SFTP, qualquer ação que abre janela
- Elemento: `Dialog::*` em `dialog_ui`
- Mockup: nova pasta e renomear são edição na própria linha da árvore (campo de 24 px, `fsEditRow`); "Excluir do servidor" (420 px, cabeçalho de 44 px com lixeira, "Excluir `caminho` e tudo o que está dentro (3 itens)?", nota "O servidor não tem lixeira: não dá para desfazer.", Cancelar com foco e "Excluir" contornado em vermelho à direita); "Permissões e dono" (480x393: caminho em caixa mono, grade Ler/Gravar/Executar x Dono/Grupo/Outros, Octal "755" com "drwxr-xr-x" ao lado, Dono e Grupo com nome + número, "Aplicar às subpastas e arquivos", Cancelar | Aplicar à direita); enviar abre o seletor de arquivos do sistema
- App: caixas de ~430 px sem cabeçalho de 44 px, sem ícone, sem X, margem de 4 px, título solto em 16 px; botão primário primeiro e à esquerda ("Aplicar | Cancelar", "Excluir | Cancelar" com Excluir verde-água primário); "Nova pasta" e "Renomear" em janela; excluir diz "Excluir a pasta /home/pdv/caixa e tudo o que há nela? Não há como desfazer."; permissões com rótulos minúsculos ("ler", "gravar", "dono"), octal "2755" de 4 dígitos, sem o texto `drwxr-xr-x`, só `uid`/`gid` numéricos, sem "Aplicar às subpastas e arquivos"; "Enviar" pede o caminho digitado em vez do seletor do sistema
- Severidade: visível
- Código: `sftp/mod.rs:960-1030` (`dialog_ui`), `sftp/mod.rs:1115` (`permissions_grid`)
- Captura: [ses-08-sftp-permissoes.png](auditoria-mockup/ses-08-sftp-permissoes.png)

#### SES-26: Transferências sem barra de título e com "Baixar em" a mais
- Tela: coluna SFTP, parte de baixo
- Elemento: `.transfers` (`transfersHtml`, l. 3376)
- Mockup: barra de 32 px igual à das colunas: "Transferências" 12px/600 + resumo fraco ("1 em andamento, 1 com erro, 1 concluída" ou "nenhuma") + "Limpar" fantasma só quando há concluída; cada item: ícone baixar/enviar, nome em mono, botão fantasma "Cancelar"/"Repetir"/"Abrir pasta", barra de progresso fina e linha "Concluído, 4 KB para /home/pdv/caixa"
- App: "Transferências" em 13 px sem barra nem resumo, botão "limpar" minúsculo com borda sempre visível; linha extra "Baixar em [abrir] [campo de caminho]"; item = "↑ hostname" e uma barra larga com o texto "concluído, 19 B" dentro dela, sem destino e sem botão
- Severidade: visível
- Código: `sftp/mod.rs:826-905` (`transfers_ui`)
- Captura: [ses-07-sftp.png](auditoria-mockup/ses-07-sftp.png)

#### SES-27: sem seleção múltipla nem barra de lote no SFTP
- Tela: coluna SFTP, Ctrl+clique em dois itens
- Elemento: `.fs-batch` (`fsBatchHtml`, l. 3058) e menu "N selecionados"
- Mockup: "2 selecionados · 1,2 GB", X, "Baixar", "Permissões…", "Excluir…"
- App: só no código: `row` trata clique simples (`sftp/mod.rs:698`), não há conjunto de selecionados
- Severidade: visível
- Código: `sftp/mod.rs:698`

### Coluna VNC

#### SES-28: barra do VNC sem Qualidade, Teclas, área de transferência, captura e tela cheia
- Tela: coluna VNC conectada
- Elemento: ferramentas de `vncCol` (l. 3409)
- Mockup: segmentado "Ajustar | 1:1" (90x24, só texto, 12 px), seletor "Qualidade auto/alta/baixa" (126x24), à direita botão "Teclas" com ícone de teclado (menu Ctrl+Alt+Del, Ctrl+Alt+F1 a F7, Alt+Tab, Super, Print Screen), olho (só ver), prancheta (área de transferência, ligada = fundo #213738 e borda #52aaab), câmera (guardar PNG), tela cheia, maximizar, minimizar
- App: segmentado com ícones dentro ("▣ Ajustar | □ 1:1", ~143x28, 13 px negrito), sem seletor de qualidade; à direita só um ícone de teclado (a dica é "Ctrl+Alt+Del" e o clique envia Ctrl+Alt+Del direto, sem menu), olho e minimizar. Faltam Teclas com menu, alternar área de transferência, captura da tela, tela cheia e maximizar
- Severidade: visível
- Código: `main.rs:2811-2860` (`vnc_column`)
- Captura: [ses-03-barras-colunas.png](auditoria-mockup/ses-03-barras-colunas.png)

#### SES-29: faixa de queda sem contagem regressiva e sem limite de tentativas
- Tela: sessão com VNC, servidor VNC parado (`docker stop`)
- Elemento: `.banner` (`lostText`, l. 2632)
- Mockup: 36 px; "**Conexão perdida** (conexão recusada). Nova tentativa em 4 s, tentativa 2 de 5. O histórico…"; para na 5ª ("Parou após 5 tentativas", faixa vermelha, estado "Desconectada", botão "Fechar a aba" no cabeçalho); botões pequenos de 24 px "Reconectar agora" e "Parar"
- App: ~40 px; "**Conexão perdida** (connection error: Connection refused (os error 111)). Tentativa 6. O histórico…" e segue em "Tentativa 8": sem "Nova tentativa em N s", sem "de 5", passa de 5; motivo em inglês cru; "Reconectar agora" em botão de 28 px
- Severidade: visível
- Código: `main.rs:2940` (`lost_banner`), `main.rs:979`, `locales/pt-BR/app.ftl:7`

### Coluna SSH (terminal)

#### SES-30: na largura padrão (420 px) o "+" e o "+N" ficam em cima de "Comandos"
- Tela: sessão com SFTP, VNC e SSH em 1440 px (layout padrão)
- Elemento: barra da coluna SSH
- Mockup: "SSH", abas, "+", ícones Comandos e Em várias, "…", maximizar, minimizar, sem sobreposição
- App: "Termin…" , depois o "+" desenhado sobre a palavra "Comandos" ("ma+dos"); com dois ou mais terminais aparece "+1"/"+2" também por cima. Clicar em "Comandos" (x=1181 e x=1196) abriu um terminal novo nas duas tentativas; o menu Comandos não abriu enquanto a coluna tinha 420 px
- Severidade: bloqueia
- Código: `terminal/mod.rs:431-475` (`tabs_ui` usa `max(TAB_MIN)` mesmo sem espaço), `terminal/mod.rs:479-513`, `main.rs:3270-3272`
- Captura: [ses-09-terminal-barra.png](auditoria-mockup/ses-09-terminal-barra.png)

#### SES-31: abas do terminal dizem "Terminal 1" e cortam com reticências
- Tela: barra da coluna SSH
- Elemento: `.ttab`
- Mockup: rótulo "1 bash", "2 tail -f /v…" (número + processo), JetBrains Mono 12 px, largura pelo conteúdo (88 a 105 px), dica "Terminal 1: bash"
- App: "Terminal 1" (vira "Termin…" em 88 px); com espaço cada aba ocupa 136 px fixos
- Severidade: visível
- Código: `terminal/mod.rs:166`, `locales/pt-BR/terminal.ftl:2`, `terminal/mod.rs:323-324`
- Captura: [ses-09-terminal-barra.png](auditoria-mockup/ses-09-terminal-barra.png)

#### SES-32: botão "log" minúsculo e sem o estado "Gravando"
- Tela: barra da coluna SSH
- Elemento: botão Log
- Mockup: "Log" com ícone; gravando vira ponto vermelho + "Gravando"; ao parar, aviso "Log salvo em <caminho>" com "Copiar caminho"
- App: "log" em minúsculas; gravando só fica com fundo de selecionado, mesmo texto; não vi aviso ao parar
- Severidade: detalhe
- Código: `terminal/mod.rs:484-492`, `locales/pt-BR/terminal.ftl:6`

#### SES-33: clique direito no terminal não abre menu
- Tela: terminal, clique direito
- Elemento: `termMenu` (l. 3636)
- Mockup: menu de 240 px: "Copiar" `Ctrl+Shift+C` (apagado sem seleção), "Colar" `Ctrl+Shift+V`, "Colar como comando (2 linhas)", "Selecionar tudo", separador, "Buscar" `Ctrl+Shift+F`, "Limpar", "Gravar log"
- App: nenhum menu; o clique direito só copia a seleção
- Severidade: visível
- Código: `terminal/view.rs:218-223`

#### SES-34: busca do terminal embaixo, sem contagem
- Tela: terminal, botão da lupa ou Ctrl+Shift+F
- Elemento: `.findbar` (l. 3559)
- Mockup: faixa de 33 px logo abaixo da barra da coluna, fundo #191d1d; campo de 24 px que ocupa a sobra, texto de dica "Buscar no histórico deste terminal"; contagem mono "1 de 1"; setas e X à direita; dicas "Anterior (Shift+Enter)" e "Próxima (Enter)"
- App: campo de ~200x28 no rodapé do terminal (y=842), sem fundo de faixa, setas e X colados no campo, sem contagem; dica "Buscar no histórico"; dicas trocadas "Anterior (Enter)" / "Próxima (Shift+Enter)" (só no código)
- Severidade: visível
- Código: `terminal/view.rs:338-385`, `locales/pt-BR/terminal.ftl:24-26`
- Captura: [ses-10-busca-terminal.png](auditoria-mockup/ses-10-busca-terminal.png)

#### SES-35: menu do IP sem cabeçalho nem ícones
- Tela: terminal, Ctrl+clique num IP
- Elemento: `ipMenu` (l. 3666)
- Mockup: cabeçalho com o IP, "⚡ Conexão rápida a 192.0.2.50", "Copiar" com ícone; IPs sempre com sublinhado pontilhado verde-água
- App: dois botões padrão "Conexão rápida a 192.0.2.50 (nova janela)" e "Copiar", sem cabeçalho nem ícone; o IP só ganha sublinhado com Ctrl e o mouse em cima
- Severidade: detalhe
- Código: `terminal/view.rs:401-416`, `locales/pt-BR/terminal.ftl:29`

#### SES-36: estado sem terminal
- Tela: coluna SSH depois de fechar o último terminal
- Elemento: `.empty`
- Mockup: centrado, "**Nenhum terminal aberto**" e "Use + na barra ou Ctrl+T."; a barra mantém Log (desabilitado) e a lupa
- App: texto fraco no canto de cima à esquerda "Nenhuma aba aberta. Use + para abrir um terminal."; Log e lupa somem da barra
- Severidade: detalhe
- Código: `terminal/mod.rs:579`, `locales/pt-BR/terminal.ftl:11`

#### SES-37: terminal não acompanha o tema do app
- Tela: sessão nos temas Claro, Nord e Dracula
- Elemento: fundo e cores do terminal
- Mockup: `termTheme: 'follow'` (l. 1016): Claro #fbfcfc com texto #232727, Nord #242933, Dracula #21222c, Alto contraste #000
- App: sempre o "ShellView escuro" (#0e1111 com texto claro), inclusive no tema Claro
- Severidade: visível
- Código: `prefs.rs:100` (`terminal_theme: theme::SHELLVIEW_TERMINAL`)
- Captura: [ses-15-tema-claro.png](auditoria-mockup/ses-15-tema-claro.png)

### Diálogos da sessão

#### SES-38: diálogo Portas mais estreito e sem as caixas
- Tela: Portas de <conexão>
- Elemento: `portsDialog` (l. 2586)
- Mockup: 760 px; "Nenhum encaminhamento…" em caixa (#191d1d, borda #373b3b, 8x12); lista em moldura com linhas de 36 px: ponto + estado, etiqueta "-L" com borda, `localhost:15432 → 127.0.0.1:5432` em mono forte + nota, "local", botão; formulário "Avulso" em moldura com legenda 13px/600, campo do host ocupando a sobra e "Iniciar" na ponta direita; texto de dica dos campos em mono
- App: 640 px; texto solto sem caixa; linha sem moldura, "-L" sem etiqueta e fraco, "· só nesta sessão local" colado; legenda fraca de 12 px, sem moldura; campo do host de 180 px e "Iniciar" no meio; dica "porta" em Inter
- Severidade: visível
- Código: `ports.rs:174` (`dialog`)
- Captura: [ses-11-portas.png](auditoria-mockup/ses-11-portas.png)

#### SES-39: Desconectar com processo rodando não pergunta
- Tela: terminal com `sleep 300` rodando, botão Desconectar
- Elemento: `closeSession` (l. 2503)
- Mockup: "Desconectar Estação 301?" com "Desconectar interrompe:", a lista (Terminal 2: tail -f…, download de …), "Não perguntar de novo para esta sessão", "Continuar conectado" (foco) e "Desconectar" (vermelho)
- App: fecha na hora, sem pergunta (não testei com transferência em andamento)
- Severidade: visível
- Código: `main.rs:998` (`close_tab`)

#### SES-40: conexão rápida no formulário antigo
- Tela: busca do catálogo com `ops@localhost:2222`, Enter
- Elemento: `quickPrompt` (l. 2350)
- Mockup: diálogo de 480 px "⚡ Conexão rápida a <host>" com X; Usuário; Autenticação em segmentado "Senha | Chave | Agente SSH"; Senha (ou Arquivo da chave); nota com cadeado "Nada daqui é salvo. Para guardar, use "Salvar no catálogo" depois de entrar."; Cancelar | Conectar (primário) à direita
- App: caixa de ~240 px sem cabeçalho: "Conexão rápida", "Nada do que for digitado aqui é salvo.", campos Host, Usuário SSH, Porta SSH, Senha SSH, Chave privada, Frase-senha; "Conectar | Fechar" à esquerda. Ao conectar, a janela de chave de host abre por cima e o formulário continua desenhado atrás dela
- Severidade: visível
- Código: `main.rs:1796` (`quick_ui`), `locales/pt-BR/app.ftl:41-42`
- Captura: [ses-12-conexao-rapida.png](auditoria-mockup/ses-12-conexao-rapida.png)

#### SES-41: sessão de conexão rápida sem "Salvar no catálogo"
- Tela: cabeçalho de sessão aberta por conexão rápida
- Elemento: `.chip.quick` (l. 2676)
- Mockup: chip de 289x24 "Conexão rápida, não salva [Salvar no catálogo]" no lugar do grupo; o menu da aba também tem "Salvar no catálogo…"
- App: nada; não há como salvar a conexão rápida depois de entrar
- Severidade: visível
- Código: `main.rs:3102`

#### SES-42: chave de host: diferenças de texto
- Tela: chave desconhecida e chave que mudou
- Elemento: `hostKeyPrompt` (l. 4328), `keyChangedDialog` (l. 4299)
- Mockup: "Primeira conexão SSH a Docker SSH `127.0.0.1:2222`" (nome antes do endereço); na chave que mudou "Gravada em 23/11/2026 (ssh-ed25519)"; a pergunta vem antes de abrir a aba
- App: "Primeira conexão SSH a `127.0.0.1:2222`" sem o nome; "Gravada" sem data nem tipo; a aba já está aberta em "conectando" e, ao cancelar, fica uma aba em falha; a tela de falha da chave trocada orienta "O host recusou a conexão. Confira a porta e se o serviço está no ar." (o mesmo texto aparece em senha recusada)
- Severidade: detalhe
- Código: `main.rs:1819`, `main.rs:1951`, `locales/pt-BR/app.ftl:133`

#### SES-43: pedido de usuário e senha com o campo deslocado
- Tela: "Entrar em <conexão>"
- Elemento: `secretPrompt` (l. 4267)
- Mockup: rótulo em coluna de 136 px, campo de 282 px em x=653 até a margem direita; `ops@host` em mono forte; caixa de marcar preenchida em verde-água
- App: campo de 250 px em x=596 (sobra 89 px à direita); `ops@127.0.0.1` sem negrito; caixa de marcar só com contorno
- Severidade: detalhe
- Código: `main.rs:1922` (`login_ui`)

#### SES-44: dica da aba
- Tela: mouse parado sobre uma aba
- Elemento: `title` da aba (l. 1567)
- Mockup: "Estação 301 · 192.0.2.31 · Conectada · Ctrl+1"
- App: "Docker senha: não conectou" (sem host e sem o atalho)
- Severidade: detalhe
- Código: `main.rs:2547`

### Fora da área
- Busca do catálogo: a linha "Conectar a ops@localhost:2222 sem salvar" tem ~30 px, alvo sem mono/negrito e "nada daqui é salvo · Enter" como texto (mockup: 36 px, alvo em mono forte, `Enter` em `kbd`).
- Peça da grade "Docker co…" corta o nome com o botão "Abrir" por cima do espaço do título.

### Conferido e igual
- Altura das barras: abas 36, cabeçalho 40, barra de coluna 32, status 24; colunas padrão SFTP 280 / VNC no meio / SSH 420 em 1440.
- Aba ativa: borda superior de 2 px verde-água, título 13px/600, ponto a 12 px, X de 24 px; botão do meio fecha a aba; números `[1]`, `[2]` com Ctrl seguro.
- Faixas de coluna minimizada de 28 px com seta e título na vertical; alternador SFTP/VNC/SSH liga e desliga; serviço ausente riscado.
- Ctrl+B mostra e esconde a lateral dentro da sessão.
- Empilhamento em 1024 e 720 (SFTP, VNC, SSH um sobre o outro) e "Ajustar" escalando a tela para a largura.
- Etiqueta "Captura total · Ctrl direito libera" antes do segmentado.
- Janela de chave desconhecida (480 px, foco em Cancelar, caixa da impressão digital) e de chave que mudou (caixa vermelha, duas impressões, Copiar detalhes / Remover a chave antiga… / Fechar); "Remover a chave antiga" pede o host e mantém o botão desabilitado.
- Aviso "Sessão com X fechada." com "Reabrir" na barra de status.
- Botões da tela de falha: "Tentar de novo" (primário), "Editar conexão", "Copiar detalhes".
- Temas Nord, Dracula e Alto contraste: casca, cabeçalho e barras com as cores do mockup (fora o terminal, SES-37).

### Não verificado
- Seletor de arquivos do sistema e arrastar arquivos para a árvore (área de soltar): sem gerenciador de janelas no Xvfb.
- Colar com confirmação ("Colar 2 linhas como comando"): `xclip` no Xvfb não entregou o texto ao app; no código (`terminal/view.rs:326`) o texto colado vai direto ao shell, sem janela.
- Divisórias: o arrasto por `xdotool` moveu a borda do SFTP de 279 para 310 com 100 px de arrasto; não deu para separar limite de coluna de falha do roteiro. Setas no divisor não testadas.
- Transbordo com muitas abas: em 720 as abas a mais ficam cortadas à direita nos dois; não testei rolagem com a roda nem se a aba ativa é trazida à vista.
- `-R`, estado "aguardando a conexão" e erro "porta já em uso" no diálogo Portas.
- Seletor de monitor, 1:1 com rolagem e área de transferência do VNC; salto (etapas Salto/Destino); catálogo da equipe ("somente leitura" no cabeçalho).
- Desconectar com transferência em andamento; fila com retomada; edição no editor local.
- Estados de hover e pressionado dos botões das barras.

## EDI: Editor de conexão, importação e diálogos de grupo

App em Xvfb 1440x900 (tema `dark`, salvo indicação), mockup em Chrome headless 1440x900. Medidas do mockup por `getBoundingClientRect`; do app por recorte das capturas e varredura de pixels. Capturas em `docs/auditoria-mockup/edi-NN-*.png`, mockup à esquerda.

#### EDI-01: janela do editor alarga de 760 para ~1128 px ao escolher "Agente SSH"
- Tela: Editor de conexão, seção SSH e SFTP, Autenticação = Agente SSH
- Elemento: caixa de nota do agente e a janela inteira
- Mockup: janela fixa 760x540 (x340..1100); nota em caixa de 386 px com o texto quebrado em 3 linhas (689,349 386x68), linha 4387 e CSS 661
- App: a nota não quebra linha; a janela passa a ocupar x157..1285 (~1128 px), a linha do cabeçalho termina em x917 e o X fica em x897, no meio da janela; a navegação lateral se desloca de x340 para x157. Voltando para Portas a janela volta a 760 px. É o defeito "janela muda de tamanho ao trocar de seção"
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:683` (`note_box` dentro do `Grid`), `connection_form.rs:1020`
- Captura: [edi-01-agente-janela-alarga.png](auditoria-mockup/edi-01-agente-janela-alarga.png)

#### EDI-02: tabela de encaminhamentos com colunas estreitas e texto cortado
- Tela: Editor, seção Portas, com uma linha de encaminhamento
- Elemento: campos Escuta, Destino, Porta e as colunas da tabela
- Mockup: grade `112px 72px 1fr 64px 76px 28px` (Tipo 112, Escuta 72, Destino 142, Porta 64, "Ao conectar" 76, lixeira 24), ocupa os 534 px; "15432", "127.0.0.1" e "5432" aparecem inteiros (CSS 380, linha 4439)
- App: Escuta ~40 px mostra "1543", Destino ~42 px mostra "127.", Porta ~36 px mostra "432" cortado à esquerda; a tabela ocupa ~370 px e sobra espaço à direita. Fonte dos campos 13 px (mockup 12 px)
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:791` (larguras em 813-838)
- Captura: [edi-02-encaminhamentos-colunas.png](auditoria-mockup/edi-02-encaminhamentos-colunas.png)

#### EDI-03: depois do erro em Host, a primeira tecla tira o foco do campo
- Tela: Editor, Geral, Host vazio, Salvar, digitar
- Elemento: campo Host com erro
- Mockup: o foco vai para o campo com erro e a digitação continua nele (linhas 4493, 4149)
- App: ao digitar "abc" só o "a" entra; o erro some e o campo perde o foco, "bc" se perde (repetido duas vezes, também com "192.0.2.31" que virou "1")
- Severidade: bloqueia
- Código: `crates/shellview/src/components.rs:383` (com erro o campo fica dentro de `ui.vertical`, sem erro não; o id muda), `connection_form.rs:546`
- Captura: [edi-05-servicos-nav-nao-esconde.png](auditoria-mockup/edi-05-servicos-nav-nao-esconde.png) (Host "1" à direita)

#### EDI-04: clicar no seletor de cor do grupo fecha o menu e não abre nada
- Tela: Lateral, botão direito num grupo, quadrado de cor "Cor do grupo"
- Elemento: escolha de cor do grupo
- Mockup: item "Cor…" abre a janela "Cor de Filiais / Filial 117" (480x529): área de cor, Hex/R/G/B, 6 sugestões, tabela "Onde a cor aparece (mínimo 3:1 para marcador)" com 4 fundos, "Texto sobre a cor", Cancelar e "Usar esta cor" (linha 5291)
- App: o menu tem um botão de cor do egui e o rótulo "Cor do grupo"; ao clicar o menu fecha e nenhum seletor aparece (repetido 3 vezes). Não existe a janela do mockup nem a checagem de contraste
- Severidade: bloqueia
- Código: `crates/shellview/src/catalog_view.rs:975`
- Captura: [edi-13-cor-do-grupo.png](auditoria-mockup/edi-13-cor-do-grupo.png)

#### EDI-05: não existe "Credenciais padrão do grupo" nem herança no editor
- Tela: menu do grupo; Editor, SSH e SFTP; Várias conexões
- Elemento: `groupCredDialog`, faixa "Herdado de …" com Sobrescrever/Voltar a herdar
- Mockup: item "Credenciais padrão do grupo…" abre janela de 480 px (Usuário, Autenticação, Senha/Arquivo da chave, Salto, Remover/Cancelar/Salvar; linha 4227). No editor, faixa `.inh-row` "Herdado de Filiais / Filial 117: pdv · chave ~/.ssh/filial117_ed25519" com botão "Sobrescrever" (554,250; botão 95x24) e campos travados com borda tracejada (linha 4381)
- App: nenhum dos dois existe; não há ocorrência de herança no código (`grep inherit` vazio). Não consta em ROADMAP/HANDOFF
- Severidade: bloqueia
- Código: `crates/shellview/src/catalog_view.rs:960-990` (menu do grupo), `connection_form.rs:630`
- Captura: [edi-03-ssh-chave-salto.png](auditoria-mockup/edi-03-ssh-chave-salto.png) (o app não tem a faixa)

#### EDI-06: "Nova conexão" sem a seta dividida; itens foram para o "…"
- Tela: Catálogo, barra de ferramentas
- Elemento: botão dividido e menu `newMenu`
- Mockup: botão 133x28 + seta 24x28 colada; menu de 229 px com ícones: "Uma conexão [Ctrl+N]", "Várias conexões…", separador, "Importar de outro programa…", "Importar do ~/.ssh/config…", itens de 28 px (linha 4049)
- App: botão único sem seta. "Várias conexões...", "Importar de outro programa...", "Importar do ~/.ssh/config...", "Importar catálogo...", "Exportar catálogo..." ficam no "…", sem ícones, itens de 32 px, sem "Uma conexão Ctrl+N", reticências "..." em vez de "…"
- Severidade: visível
- Código: `crates/shellview/src/catalog_view.rs:600-622`
- Captura: [edi-07-menu-nova-conexao.png](auditoria-mockup/edi-07-menu-nova-conexao.png)

#### EDI-07: conexão nova abre só com VNC marcado
- Tela: Editor, Nova conexão, Geral
- Elemento: caixas de serviço
- Mockup: SFTP, VNC e SSH marcados (linha 4349)
- App: só VNC marcado; SSH e SFTP, Portas ficam desabilitados até marcar
- Severidade: visível
- Código: `crates/shellview/src/catalog.rs:104`
- Captura: [edi-06-nova-conexao-servicos-padrao.png](auditoria-mockup/edi-06-nova-conexao-servicos-padrao.png)

#### EDI-08: seção de serviço desmarcado continua na navegação
- Tela: Editor, Geral com SFTP e SSH desmarcados
- Elemento: navegação lateral
- Mockup: só "Geral" e "VNC" (linha 4461); sem nenhum serviço, só "Geral"
- App: mantém Geral, SSH e SFTP, Portas, VNC; a seção abre com os campos tracejados e a nota "Marque SSH ou SFTP em Geral para usar estes campos."
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:464`, `:632`
- Captura: [edi-05-servicos-nav-nao-esconde.png](auditoria-mockup/edi-05-servicos-nav-nao-esconde.png)

#### EDI-09: Observações com 32 px corta a segunda linha
- Tela: Editor, Geral
- Elemento: campo Observações
- Mockup: textarea 386x50 (2 linhas, padding 6/8, alça de redimensionar)
- App: ~380x32 com texto de 2 linhas, "pico." cortado embaixo; vazio fica com 28 px (uma linha). Sem alça
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:591`
- Captura: [edi-04-geral-erro-host-observacoes.png](auditoria-mockup/edi-04-geral-erro-host-observacoes.png)

#### EDI-10: campos de senha estreitos e caixa "apagar" que o mockup não tem
- Tela: Editor, SSH e SFTP (Senha, Senha da chave) e VNC (Senha)
- Elemento: campo de segredo
- Mockup: campo de 386 px, sem controle ao lado
- App: campo de ~250 px seguido de caixa "apagar"
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:1076`
- Captura: [edi-03-ssh-chave-salto.png](auditoria-mockup/edi-03-ssh-chave-salto.png)

#### EDI-11: falta o botão "Escolher…" do arquivo da chave
- Tela: Editor, SSH e SFTP, Autenticação = Chave
- Elemento: linha Arquivo da chave
- Mockup: campo 291 px + botão "Escolher…" 87x28 (linha 4385)
- App: só o campo, largura inteira; placeholder em fonte proporcional (mockup: mono)
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:664`
- Captura: [edi-03-ssh-chave-salto.png](auditoria-mockup/edi-03-ssh-chave-salto.png)

#### EDI-12: placeholder da senha não distingue "nenhuma no cofre"
- Tela: Editor de conexão existente sem senha guardada
- Elemento: placeholder de Senha
- Mockup: "nenhuma no cofre: pedida ao conectar" quando não há senha; "em branco mantém a do cofre" quando há (linha 4383)
- App: sempre "em branco mantém a do cofre" (cofre vazio no teste)
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:631`, `:860`

#### EDI-13: dica do salto "Outro" com texto diferente e afastada
- Tela: Editor, SSH e SFTP, Salto = Outro
- Elemento: dica sob o campo
- Mockup: "A senha do salto é pedida à parte ao conectar e fica no cofre." a 4 px do campo (689,489)
- App: "O salto entra pelo agente SSH ou pelas chaves de ~/.ssh." a ~12 px do campo; placeholder "usuario@host:porta" em fonte proporcional (mockup: mono)
- Severidade: visível
- Código: `crates/shellview/locales/pt-BR/catalog.ftl:206`, `connection_form.rs:746`
- Captura: [edi-03-ssh-chave-salto.png](auditoria-mockup/edi-03-ssh-chave-salto.png)

#### EDI-14: lista do salto e do grupo cortada em ~200 px
- Tela: Editor, lista de Salto e de Grupo
- Elemento: lista suspensa
- Mockup: select nativo; opção do salto "Estação 302 (est302)" (nome e host do prompt)
- App: popup mostra 5 a 6 itens e corta o resto; "Outro: usuario@host:porta" só aparece rolando; Grupo corta em "Quiosques". Opção no formato "Estação 302 (ops@192.0.2.32)". Seta é triângulo cheio (mockup: chevron)
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:706`, `:576`

#### EDI-15: Enter num campo não salva
- Tela: Editor, foco em Host, Enter
- Elemento: envio do formulário
- Mockup: Enter em campo de texto envia o formulário (= Salvar, linha 4361)
- App: nada acontece
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:402`

#### EDI-16: clique fora fecha o editor
- Tela: Editor aberto, clique no véu
- Elemento: fechamento
- Mockup: janela com formulário não fecha por clique fora (linha 4119)
- App: sem alteração, fecha; com alteração, mostra "Há alterações não salvas."
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:446`

#### EDI-17: rodapé do editor some em janela baixa
- Tela: Editor com a janela em 720x500
- Elemento: altura da janela
- Mockup: `max-height: 88vh`: janela 440 px, corpo encolhe e o rodapé fica à vista (y421..469)
- App: mantém 540 px; rodapé com Testar/Cancelar/Salvar fica cortado na borda de baixo. Em 720 de largura o app centra e corta os dois lados (ícone do título, "Geral" e X); o mockup encosta em x0 e corta só à direita
- Severidade: visível
- Código: `crates/shellview/src/connection_form.rs:22-23`, `:412`
- Captura: [edi-14-editor-720x500-rodape.png](auditoria-mockup/edi-14-editor-720x500-rodape.png)

#### EDI-18: erro de campo desalinha o rótulo e esconde a borda vermelha
- Tela: Editor, Geral, Host vazio, Salvar
- Elemento: linha Host
- Mockup: rótulo alinhado ao campo; borda `--danger` no campo; erro 12 px abaixo
- App: rótulo "Host" centrado no bloco campo+erro (desce ~13 px); o campo mostra o anel de foco no lugar da borda vermelha
- Severidade: detalhe
- Código: `crates/shellview/src/components.rs:383`
- Captura: [edi-04-geral-erro-host-observacoes.png](auditoria-mockup/edi-04-geral-erro-host-observacoes.png)

#### EDI-19: erro de serviços com texto diferente
- Tela: Editor, Geral, nenhum serviço, Salvar
- Elemento: mensagem de erro
- Mockup: "Marque ao menos um serviço." colado às caixas (541,498)
- App: "marque ao menos um serviço" (minúscula, sem ponto), ~12 px abaixo
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:617`

#### EDI-20: título "Serviços desta máquina" sem negrito
- Tela: Editor, Geral
- Elemento: h4
- Mockup: 13 px peso 600, `#f2f8f8`, a 0 px do campo acima
- App: peso normal, ~8 px mais abaixo
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:600-601`
- Captura: [edi-04-geral-erro-host-observacoes.png](auditoria-mockup/edi-04-geral-erro-host-observacoes.png)

#### EDI-21: caixas de marcação diferentes
- Tela: Editor (serviços, Túnel, Iniciar), Várias conexões, prévia da importação
- Elemento: checkbox
- Mockup: 16x16, preenchida com o destaque e visto escuro; rótulo do Túnel em `--text`
- App: nas caixas de serviço 14x14 com preenchimento mais claro e visto fino; nas demais (`ui.checkbox`) ~12 px só com contorno e visto, rótulo em branco forte
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:1048`, `:840`, `:874`

#### EDI-22: espaçamentos da seção Portas e caixa "Nenhum" encolhida
- Tela: Editor, Portas sem encaminhamento
- Elemento: nota, caixa e botão
- Mockup: caixa "Nenhum. Ex.: …" com 534 px de largura; 16 px entre nota, caixa e botão (y241, 291, 341)
- App: caixa do tamanho do texto (~483 px); 8 px entre os blocos
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:766-786`

#### EDI-23: largura útil do painel 8 px menor; janela 2 px maior
- Tela: Editor
- Elemento: campos e borda
- Mockup: campos x689..1075 (386); janela 760x540 com a borda dentro (x340..1099, y180..719)
- App: campos x688..1068 (380); borda por fora: x339..1100, y179..720 (762x542)
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:505`, `:406`

#### EDI-24: peso da fonte de botões e do segmentado
- Tela: Editor, rodapé e Autenticação
- Elemento: rótulos
- Mockup: botões peso 500; opção não escolhida do segmentado 500 em `#d3d9d9`; "Cancelar" 78 px
- App: rótulos em negrito (600) e branco forte; "Cancelar" 75 px
- Severidade: detalhe
- Código: `crates/shellview/src/components.rs` (button, segmented)

#### EDI-25: resultado do teste com textos diferentes
- Tela: Editor, Testar conexão
- Elemento: faixa de resultado
- Mockup: "SSH 22: respondeu, login aceito" e "VNC 5900: respondeu pelo túnel"
- App: "SSH 22: sem resposta em 5 s" (host de teste fora do ar) e "VNC 5900: pelo túnel: testada ao conectar" com ponto verde sem ter testado; o teste lê só o banner, sem login
- Severidade: detalhe
- Código: `crates/shellview/src/connection_form.rs:920`, `catalog.ftl:190`

#### EDI-26: Duplicar não abre o editor "Editar a cópia"
- Tela: menu da conexão, Duplicar
- Elemento: fluxo de duplicar
- Mockup: cria "Estação 401 (cópia)" e abre o editor com título "Editar a cópia" e o nome selecionado (linha 4072); último acesso zerado
- App: cria a cópia e só a seleciona; a barra de status mostra "último acesso há 12 h" para a cópia
- Severidade: visível
- Código: `crates/shellview/src/catalog_view.rs:1764`

#### EDI-27: "Mover para" é submenu
- Tela: menu da conexão
- Elemento: mover para grupo
- Mockup: cabeçalho "Mover para grupo" e os grupos na própria lista (linha 3996)
- App: item "Mover para ▸" com submenu
- Severidade: detalhe
- Código: `crates/shellview/src/catalog_view.rs:1771`

#### EDI-28: "Excluir grupo" desabilitado para grupo com conexões
- Tela: menu do grupo Filiais / Filial 117
- Elemento: Excluir grupo
- Mockup: "Excluir grupo…" em vermelho com lixeira; abre "Excluir Filiais / Filial 117" com "O grupo tem 5 conexões", lista "Mover para", nota de desfazer e botão "Excluir e mover 5" (linha 4087)
- App: "Excluir grupo" cinza, desabilitado; não há a janela com destino
- Severidade: visível
- Código: `crates/shellview/src/catalog_view.rs:988`
- Captura: [edi-13-cor-do-grupo.png](auditoria-mockup/edi-13-cor-do-grupo.png)

#### EDI-29: Várias conexões fora do padrão do mockup
- Tela: Várias conexões
- Elemento: formulário
- Mockup: ícone "many"; rótulos em coluna de 136 px; Grupo em select de 562 px só com grupos; Serviços em 3 caixas de 182x36; linha "Credencial"; resumo "20 endereços: 18 conexões novas, 2 já no catálogo ficam de fora."; nomes da prévia em negrito; "já existe: Estação 501" em cor de texto
- App: ícone "+"; rótulos em ~90 px; Grupo em lista do tamanho do texto, com "Topo do catálogo"; Serviços em 3 caixas simples numa linha; rótulo "Usuário"; resumo "… 2 já no catálogo."; nomes sem negrito; "já existe" em amarelo. Sem IPs a janela tem ~334 px e passa a ~612 px, recentrando, quando a prévia aparece
- Severidade: visível
- Código: `crates/shellview/src/main.rs:1775`, `import_view.rs:665`
- Captura: [edi-08-varias-conexoes.png](auditoria-mockup/edi-08-varias-conexoes.png)

#### EDI-30: não existe a janela "Importar do ~/.ssh/config"
- Tela: "Importar do ~/.ssh/config…"
- Elemento: `openSshImport`
- Mockup: janela própria de 760 px: nota "Lido de ~/.ssh/config…", tabela Host/HostName/User/Port/IdentityFile/ProxyJump com caixa por entrada, avisos em amarelo ("Curinga: vale para vários hosts, não é uma máquina.", "Já está no catálogo como Bastião filial 117."), "Grupo de destino" = "Importadas do SSH", botão "Importar 4" (linha 4829)
- App: abre o assistente geral no passo Origem com "~/.ssh/config" marcado
- Severidade: visível
- Código: `crates/shellview/src/catalog_view.rs:614`

#### EDI-31: passo Origem do assistente
- Tela: Importar de outro programa, passo 1
- Elemento: passos, lista de origens, caminho
- Mockup: passos em pílulas de 24 px com número em círculo, o atual com fundo de seleção; origens numa caixa com borda (710x133, linhas a cada 24 px); "Arquivo ou pasta" como rótulo à esquerda, campo mono de 467 px com "~/.local/share/remmina/" e botão "Escolher…"; janela 760x356
- App: passos em texto corrido "1 Origem 2 Prévia 3 Resumo"; origens sem caixa, a cada 40 px, com a origem extra "~/.ssh/config hosts do OpenSSH"; PuTTY com "sessões salvas ou exportação .reg do registro"; rótulo acima do campo, campo de largura inteira em fonte proporcional com caminho absoluto, sem "Escolher…"; janela ~470 px de altura
- Severidade: visível
- Código: `crates/shellview/src/import_view.rs:224`, `:249`
- Captura: [edi-09-importar-origem.png](auditoria-mockup/edi-09-importar-origem.png)

#### EDI-32: passo Colunas do CSV
- Tela: Importar, CSV, passo 2
- Elemento: tabela de mapeamento e nota
- Mockup: "Separador detectado: ponto e vírgula; 5 linhas além do cabeçalho."; 3 colunas ocupando 710 px (253 / 253 / select de 180), cabeçalho em negrito mono
- App: "Separador: ;; 5 linhas além do cabeçalho."; colunas coladas à esquerda (~275 px no total), listas de ~100 px, cabeçalho sem negrito; "Salvar modelo CSV" sem ícone (mockup: "Baixar modelo CSV" com ícone)
- Severidade: visível
- Código: `crates/shellview/src/import_view.rs:270`
- Captura: [edi-10-importar-colunas-csv.png](auditoria-mockup/edi-10-importar-colunas-csv.png)

#### EDI-33: passo Prévia
- Tela: Importar, passo Prévia (Remmina e CSV)
- Elemento: destino, duplicatas, lista, ignoradas, senhas
- Mockup: "Grupos em" com select de 562 px e "Duplicatas" com 220 px, rótulos em 136 px; passo concluído com visto; nome em negrito; grupo "Filiais / Filial 117"; "Ignoradas (1)" em caixa com borda, linha com selo "RDP" e "o shellview abre…"; caixa "Senhas" com ícone de chave e a opção "Importar 2 senhas salvas para o cofre do sistema"
- App: listas do tamanho do texto; passos sem visto; nome sem negrito; grupo "Filiais/Filial 117"; "já existe" em amarelo; "Ignoradas (1)" como linha recolhível sem caixa, sem selo, "o ShellView abre…"; só a frase "Senhas não são importadas: são pedidas ao conectar e guardadas no cofre." (sem importar senhas); linha do CSV com SSH+VNC mostra "· juntou SSH e VNC"; caminho absoluto no resumo
- Severidade: visível
- Código: `crates/shellview/src/import_view.rs:305`
- Captura: [edi-11-importar-previa.png](auditoria-mockup/edi-11-importar-previa.png)

#### EDI-34: passo Resumo
- Tela: Importar, resultado
- Elemento: lista de resultado
- Mockup: lista em caixa, linhas de 36 px com visto verde ou ponto; "Nenhuma senha importada: pedidas ao conectar"; aviso após desfazer "Importação desfeita."
- App: três linhas de texto sem caixa nem ícones; "Senhas não são importadas: são pedidas ao conectar e guardadas no cofre."; aviso "Desfeito."
- Severidade: visível
- Código: `crates/shellview/src/import_view.rs:420`
- Captura: [edi-12-importar-resumo.png](auditoria-mockup/edi-12-importar-resumo.png)

#### EDI-35: Exportar/Importar catálogo em janela sem o padrão
- Tela: "…" > Exportar catálogo... / Importar catálogo...
- Elemento: janela
- Mockup: abre o seletor de arquivos do sistema (linha 5505); item "Importar catálogo TOML…"
- App: janela interna de ~410 px sem cabeçalho de 44 px, sem ícone, sem X, sem margem; título, "Arquivo TOML; senhas nunca entram nele." (também na de importar), campo com caminho absoluto e botões à esquerda com o primário primeiro ("Exportar", "Cancelar")
- Severidade: visível
- Código: `crates/shellview/src/main.rs:1259-1268`

### Fora da área
- Menu "…" do catálogo: faltam "Verificar tudo", "Cancelar a verificação" e "Onde fica o catálogo"; botão "…" sem borda nem fundo (mockup 28x28 com borda).
- Menu do grupo: faltam cabeçalho, "Abrir todas (N)", "Abrir mural do grupo", "Verificar estado do grupo", ícones e `F2`.
- Menu da conexão: só "Abrir" tem ícone; "Renomear (F2)" com o atalho no texto.
- Favorita aparece com estrela vazada amarela (mockup: estrela cheia).
- Ao selecionar um cartão na grade, os cartões da linha mudam de largura e posição.
- Aviso de exclusão com ícone de informação (mockup: visto verde).

### Conferido e igual
- Editor: 760x540 centrado em 1440 e 1024; cabeçalho 44 px com ícone (lápis/+), título 14/600 e nome em cinza; navegação 176 px, itens 28 px, selecionado com fundo de seleção e 600; rótulos em coluna de 136 px; linhas a cada 36 px; rodapé 48 px com Testar à esquerda e Cancelar, Salvar, Salvar e conectar (primário) à direita.
- Textos e placeholders de Geral, SSH, VNC e Portas (fora os listados); ordem dos campos; porta com 80 px.
- Foco inicial em Nome; Tab segue Nome, Host, Grupo, Tags, Observações, serviços.
- Alterações não salvas: Esc mostra "Há alterações não salvas." com Descartar (foco) e Continuar editando; faixa de 36 px encolhe o corpo, a janela não muda.
- Erro "Informe o IP ou o nome da máquina." abre Geral.
- Cores do editor em light, nord, high-contrast e dracula (fundo, borda, primário, erro, contorno do alto contraste).
- Confirmação "Excluir conexão": 420 px, texto, Cancelar com foco e Excluir em vermelho; aviso "… excluída. Desfazer".
- Assistente: rodapé (Cancelar à esquerda, Voltar, Próximo/Importar N, Fechar), contagens, desfazer a importação funciona.
- Janela "Cor do grupo" e "Credenciais": ver EDI-04 e EDI-05 (não há o que comparar).

### Não verificado
- Seletor de arquivos do sistema: o app não usa um nos pontos testados; "Salvar modelo CSV" não foi clicado.
- Origens mRemoteNG, PuTTY, MobaXterm e ~/.ssh/config até a prévia: só Remmina e CSV foram percorridos.
- "Atualizar" e "Importar como cópia" nas duplicatas; senha mestra do MobaXterm (o app não importa senhas).
- Editor somente leitura e de equipe, e "Salvar no catálogo" de conexão rápida: áreas de equipe e sessão.
- Excluir grupo vazio; "Usar a cor do tema".
- Salvar e conectar, e o resultado do teste com host que responde.
- Temas no assistente, em Várias conexões e nos menus; 1024 e 720 nessas janelas (só o editor foi redimensionado).
- Hover e estado pressionado dos botões do editor.

## CFG: Configurações, temas, comandos, mural e equipe

Medido em 01/12/2026, Escuro 1440x900 (app em Xvfb, mockup em Chrome headless), salvo indicação. Retângulo da janela do app medido pelos pixels da borda `#6c7171`; no mockup, por `getBoundingClientRect`.

Retângulo da janela Configurações por seção:

| Seção | Mockup | App |
|---|---|---|
| Aparência, Sessão, Terminal, Teclado (parado), Comandos, Equipe, Atualizações, Diagnóstico, Sobre | 760x540 em (340,180) | 762x606 em (339,147) |
| Catálogo | 760x540 | 775x606 em (333,147) |
| Privacidade | 760x540 | 917x606 em (262,147) |
| Teclado, gravando um atalho | 760x540 | 850x606 em (295,147) |
| Teclado, conflito de atalho | 760x540 | 841x606 em (299,147) |
| Conexão, Dados | 760x540 | seção não existe |

### Configurações: janela

#### CFG-01: janela alarga em Privacidade (917 px)
- Tela: Configurações > Privacidade
- Elemento: janela inteira
- Mockup: 760x540 fixos em todas as 13 seções (`.dialog.wide`, linha 661)
- App: 917x606; a janela salta 77 px para a esquerda ao entrar na seção e volta ao sair. A tabela "Chaves de host salvas" (Host, Algoritmo, Impressão digital, Remover) empurra a largura
- Severidade: visível
- Código: `settings_view.rs:153` (`ui.horizontal_top` sem limite de largura), `settings_view.rs:855` (`host_keys_ui`)
- Captura: [cfg-01-janela-alarga-privacidade.png](auditoria-mockup/cfg-01-janela-alarga-privacidade.png)

#### CFG-02: cabeçalho e linha do cabeçalho não acompanham a janela alargada
- Tela: Configurações > Privacidade (e Catálogo, Teclado gravando)
- Elemento: barra "Configurações", botão X, linha sob o cabeçalho
- Mockup: cabeçalho ocupa a largura toda, X a 8 px da borda direita
- App: cabeçalho e linha param em 760 px; o X fica no meio da janela (x=1003 numa janela que vai até 1178) e sobram 157 px sem linha à direita
- Severidade: visível
- Código: `settings_view.rs:150` (`dialog_header` desenhado antes de a linha alargar)
- Captura: [cfg-01-janela-alarga-privacidade.png](auditoria-mockup/cfg-01-janela-alarga-privacidade.png)

#### CFG-03: janela alarga em Catálogo (775 px)
- Tela: Configurações > Catálogo
- Elemento: janela inteira
- Mockup: 760x540
- App: 775x606; a dica "JPEG 2, compressão 9, até 360 px de largura; também muda na própria grade" não quebra e empurra a janela
- Severidade: visível
- Código: `settings_view.rs:1197` (`thumbnails_ui`)
- Captura: [cfg-02-catalogo-largura-e-conteudo.png](auditoria-mockup/cfg-02-catalogo-largura-e-conteudo.png)

#### CFG-04: janela alarga ao gravar atalho (850 px) e no conflito (841 px)
- Tela: Configurações > Teclado, clique num atalho; depois Ctrl+B em "Buscar"
- Elemento: janela inteira
- Mockup: 760x540; a célula do atalho tem largura fixa de 120 px
- App: 850 px com "Aperte as teclas… Esc cancela" e 841 px com a linha de conflito; "Cancelar" fica cortado na borda direita ("Cancela")
- Severidade: visível
- Código: `settings_view.rs:706` (`keyboard_ui`)
- Captura: [cfg-03-teclado-conflito-alarga.png](auditoria-mockup/cfg-03-teclado-conflito-alarga.png)

#### CFG-05: Esc no conflito de atalho fecha a janela inteira
- Tela: Configurações > Teclado, conflito aberto, Esc
- Elemento: tecla Esc
- Mockup: Esc cancela a gravação e a janela fica
- App: a janela Configurações fecha (captura seguinte sem janela)
- Severidade: visível
- Código: `settings_view.rs:176` (`should_close() && !recording`; o conflito não conta como gravação)

#### CFG-06: altura da janela 606 em vez de 540
- Tela: Configurações, todas as seções
- Elemento: janela
- Mockup: 540 px (44 de cabeçalho + 494 de corpo)
- App: 606 px (corpo de 560)
- Severidade: visível
- Código: `style.rs:104` (`SETTINGS_WINDOW_HEIGHT = 560`)

#### CFG-07: em 720 px a janela é cortada dos dois lados
- Tela: janela do app com 720 de largura, Configurações aberta
- Elemento: janela
- Mockup: fica em x=0 com 760 px; só os 40 px da direita saem (o X some)
- App: centralizada e cortada dos dois lados: rótulos da navegação sem as primeiras letras, X fora da tela; em Privacidade a navegação some inteira e os botões Remover também
- Severidade: bloqueia (em 720 não dá para fechar pelo X nem remover chave)
- Código: `components.rs:852` (`dialog` com largura fixa), `style.rs:103`
- Captura: [cfg-14-720-janela-cortada.png](auditoria-mockup/cfg-14-720-janela-cortada.png)

#### CFG-08: conteúdo encosta e é cortado na borda de baixo
- Tela: Configurações > Comandos (4 ou mais comandos), Sessão
- Elemento: área rolável
- Mockup: corpo rola dentro de 494 px com 16 px de respiro e barra de rolagem
- App: o cartão seguinte aparece cortado ao meio colado na borda inferior arredondada da janela, sem barra de rolagem visível
- Severidade: visível
- Código: `settings_view.rs:164` (`ScrollArea` com `max_height` igual à altura da janela)
- Captura: [cfg-05-comandos-corte-no-rodape.png](auditoria-mockup/cfg-05-comandos-corte-no-rodape.png)

### Configurações: navegação e estrutura

#### CFG-09: faltam as seções Conexão e Dados
- Tela: Configurações, coluna da esquerda
- Elemento: lista de seções
- Mockup: 13 seções: Aparência, Catálogo, Sessão, Terminal, Teclado, Comandos, Conexão, Equipe, Dados, Atualizações, Privacidade, Diagnóstico, Sobre (linha 5095)
- App: 11; sem Conexão (tempo limite, reconexão, pasta de downloads, estado das máquinas) e sem Dados (caminho do catálogo, Abrir a pasta, Exportar TOML, Importar TOML, Importar do ~/.ssh/config, Importar de outro programa)
- Severidade: bloqueia (controles sem lugar no app)
- Código: `settings_view.rs:640` (`enum Pane`)

#### CFG-10: coluna de navegação com fundo, largura, passo e seleção diferentes
- Tela: Configurações
- Elemento: navegação
- Mockup: 176 px, fundo `--panel` #191d1d, itens de 28 px a cada 29 px, selecionado com fundo #213738, texto #f2f8f8 peso 600, sem borda (linhas 703-704)
- App: 168 px, fundo #232727 (igual ao corpo), itens a cada 32 px, selecionado com borda #52aaab de 1 px e texto na cor do acento, peso normal
- Severidade: visível
- Código: `settings_view.rs:273` (`nav_ui`, `selectable_label`), `style.rs:106`
- Captura: [cfg-04-aparencia.png](auditoria-mockup/cfg-04-aparencia.png)

#### CFG-11: títulos de seção grandes e com linha
- Tela: todas as seções
- Elemento: títulos ("Tema do app", "Layout padrão", "Atalhos"…)
- Mockup: `h4` 13 px peso 600, sem linha, 8 px abaixo (linha 706)
- App: cerca de 16 px, com linha separadora embaixo e 16 px de espaço acima; a seção Terminal ganha um título "Terminal" que o mockup não tem
- Severidade: visível
- Código: `settings_view.rs:1297` (`section`)
- Captura: [cfg-06-sessao.png](auditoria-mockup/cfg-06-sessao.png)

#### CFG-12: rótulos sem coluna fixa
- Tela: todas as seções com formulário
- Elemento: grade rótulo/controle
- Mockup: rótulo em coluna de 136 px, controle em x=689 (linha `.form`)
- App: controle logo depois do rótulo; cada linha começa num x diferente quando há mais de uma grade (Sessão: 1077 e 1066)
- Severidade: visível
- Código: `settings_view.rs:197` e demais `egui::Grid`
- Captura: [cfg-06-sessao.png](auditoria-mockup/cfg-06-sessao.png)

#### CFG-13: sem o atalho "Ctrl+," e o atalho não abre
- Tela: catálogo
- Elemento: botão Configurações da lateral
- Mockup: mostra a tecla "Ctrl+," à direita; Ctrl+, abre (ação `settings` da tabela de atalhos)
- App: sem a tecla; `xdotool key ctrl+comma` não abriu a janela
- Severidade: visível
- Código: `shortcuts.rs` (não há ação de Configurações)

### Aparência

#### CFG-14: grade de temas diferente
- Tela: Configurações > Aparência
- Elemento: cartões de tema
- Mockup: grade de 3 colunas, cartão 173x100 com borda #373b3b, prévia 155x56 (painel à esquerda, fundo à direita com faixa do acento em cima), nome dentro do cartão; ordem Escuro, Claro, Nord, Alto contraste, Dracula
- App: uma linha de 5 miniaturas de 100x52 sem cartão, barra vertical de acento à direita, nome solto 20 px abaixo; ordem Claro, Escuro, Nord, Alto contraste, Dracula
- Severidade: visível
- Código: `settings_view.rs:980` (`theme_grid`), `theme.rs:281` (ordem em `builtin`)
- Captura: [cfg-04-aparencia.png](auditoria-mockup/cfg-04-aparencia.png)

#### CFG-15: importar tema é campo de caminho, não botão
- Tela: Configurações > Aparência
- Elemento: importar tema
- Mockup: botão "Importar tema TOML…" (182x28) ao lado de "Criar tema…"
- App: campo de texto com "~/tema.shellview-theme.toml" e botão "Importar"
- Severidade: visível
- Código: `settings_view.rs:904`

#### CFG-16: texto de "Acompanhar o tema do sistema" encurtado
- Tela: Configurações > Aparência
- Elemento: caixa de seleção
- Mockup: "Acompanhar o tema do sistema: claro de dia, escuro à noite"
- App: "Acompanhar o tema do sistema"
- Severidade: detalhe

#### CFG-17: tema do terminal sem "Acompanhar o tema do app"
- Tela: Configurações > Aparência
- Elemento: seletor "Tema do terminal" e prévia
- Mockup: seletor de 386 px com Acompanhar o tema do app (padrão), shellview escuro, shellview claro, Solarized Dark, Gruvbox Dark; prévia de uma linha `ops@est301:~$ tail app.log WARN ERROR 192.0.2.10`
- App: seletor de 200 px em "shellview escuro" mesmo com o app no Claro (prévia preta em janela branca), botão "Copiar", prévia `user@host:~/logs$ ls` com 16 quadrados de cor, título "Tema do terminal" repetido acima do rótulo e nota "Os temas prontos não mudam…"
- Severidade: visível
- Código: `settings_view.rs:1039` (`terminal_theme_picker`), `settings_view.rs:1116`
- Captura: [cfg-04-aparencia.png](auditoria-mockup/cfg-04-aparencia.png)

#### CFG-18: falta "Tamanho da interface"
- Tela: Configurações > Aparência
- Elemento: seletor 90%, 100%, 110%, 125% (120 px)
- Mockup: presente (linha 5104)
- App: ausente
- Severidade: visível

#### CFG-19: falta a nota do idioma
- Tela: Configurações > Aparência
- Elemento: Idioma
- Mockup: seletor de 220 px e dica "A troca de idioma vale ao reabrir o shellview."
- App: seletor de 148 px, sem a dica
- Severidade: detalhe
- Código: `settings_view.rs:610`

### Catálogo, Sessão, Terminal

#### CFG-20: seção Catálogo com outro conteúdo
- Tela: Configurações > Catálogo
- Elemento: seção inteira
- Mockup: "Ao abrir" (Grade/Lista, 160 px), "Imagem da grade" (Guardar a tela ao fechar cada sessão VNC + dica), "Ao iniciar" (Reabrir as abas da última vez)
- App: título "Grade de miniaturas", "Taxa" (1 quadro/s) e "Qualidade" (Mínima, Baixa, Média, Alta em botões de rádio) com a dica JPEG; nenhum dos três controles do mockup
- Severidade: visível (HANDOFF já registra que a taxa não tem efeito)
- Código: `settings_view.rs:1197`
- Captura: [cfg-02-catalogo-largura-e-conteudo.png](auditoria-mockup/cfg-02-catalogo-largura-e-conteudo.png)

#### CFG-21: Sessão: campos de layout e seções extras
- Tela: Configurações > Sessão
- Elemento: Largura/Altura do SFTP e do SSH; resto da seção
- Mockup: campo de texto mono de 80 px com "px" fora, dica alinhada à coluna dos campos; depois "Conexões com layout fixo" ("Nenhuma: todas abrem com o layout padrão.")
- App: `DragValue` "280 px" de 62 px com o sufixo dentro, dica alinhada à esquerda; sem "Conexões com layout fixo" (já registrado no ROADMAP); no lugar, seções "VNC" (Qualidade JPEG, Compressão, Reconexão automática) e "SSH" (Arquivo known_hosts, Pasta das chaves) que o mockup não tem aqui
- Severidade: visível
- Código: `settings_view.rs:197`, `settings_view.rs:800`, `settings_view.rs:821`
- Captura: [cfg-06-sessao.png](auditoria-mockup/cfg-06-sessao.png)

#### CFG-22: caminho cortado nos campos SSH
- Tela: Configurações > Sessão, fim da rolagem
- Elemento: "Arquivo known_hosts"
- Mockup: não tem o campo
- App: o caminho passa da largura do campo e é cortado sem reticências; "Pasta das chaves" termina em "…"
- Severidade: detalhe
- Código: `settings_view.rs:821`

#### CFG-23: Terminal: controles diferentes
- Tela: Configurações > Terminal
- Elemento: Fonte, Tamanho, Histórico, Pasta de logs
- Mockup: Fonte (seletor 220 px: JetBrains Mono, DejaVu Sans Mono), Tamanho (seletor 80 px: 12, 13, 14, 16; padrão 13), Histórico (campo 100 px "10000" + "linhas"), Pasta de logs (campo mono de 386 px `~/.local/share/shellview/logs`)
- App: Fonte "Padrão (Hack)" + "8 fontes monoespaçadas", Tamanho em controle deslizante + "14.0 pt" (padrão 14), Histórico "10000 linhas" num `DragValue`, sem Pasta de logs; nota extra "Fonte e histórico valem também para os terminais abertos."
- Severidade: visível
- Código: `settings_view.rs:1152`
- Captura: [cfg-07-terminal.png](auditoria-mockup/cfg-07-terminal.png)

### Teclado

#### CFG-24: falta "Captura na tela VNC"
- Tela: Configurações > Teclado
- Elemento: primeiro controle
- Mockup: "Captura na tela VNC" com Captura total / Sem atalhos do sistema (220 px)
- App: "Tecla que solta o teclado" com "Ctrl direito" (no mockup essa tecla é a linha "Liberar o teclado capturado" da tabela)
- Severidade: visível
- Código: `settings_view.rs:687`

#### CFG-25: tabela de atalhos sem busca, sem moldura e com 7 das 18 ações
- Tela: Configurações > Teclado
- Elemento: tabela
- Mockup: campo "Buscar ação ou tecla" + "Restaurar todos" acima; lista com borda e linhas de 36 px; tecla em `kbd` mono dentro de um botão de 120 px; 18 ações
- App: sem busca; linhas soltas de 40 px sem borda; tecla em botão simples com fonte Inter negrito; 7 ações (faltam Configurações, Folha de atalhos, Próxima aba, Fechar a aba, mover aba, Novo terminal, Buscar no histórico, Maximizar VNC, Tela cheia, Liberar o teclado); "Restaurar todos" no fim
- Severidade: visível (as 7 ações estão registradas no ROADMAP R6)
- Código: `settings_view.rs:706`, `shortcuts.rs`
- Captura: [cfg-03-teclado-conflito-alarga.png](auditoria-mockup/cfg-03-teclado-conflito-alarga.png)

#### CFG-26: texto das linhas e nota final diferentes
- Tela: Configurações > Teclado
- Elemento: rótulos
- Mockup: "Passar o foco para a próxima coluna (com Shift, a anterior)"; nota "Setas, Enter, Esc, Delete e Ctrl+1 a 9 são fixos. Evite F8 para liberar o teclado: aplicativos em tela cheia costumam usar F8 para uma ação própria."
- App: "Passar o foco para a próxima coluna"; nota "Setas, Enter, Esc, Delete e Ctrl+1 a 9 são fixos."
- Severidade: detalhe

### Comandos

#### CFG-27: cartões de comando mais altos e afastados
- Tela: Configurações > Comandos
- Elemento: cartões
- Mockup: cartão de 110 px, 8 px entre cartões (passo de 118), campos de 28 px
- App: cartão de 114 px, 20 px entre cartões (passo de 134); cabem 3,5 cartões onde o mockup mostra 3,7 numa janela 66 px mais baixa
- Severidade: detalhe
- Código: `settings_view.rs:519`
- Captura: [cfg-05-comandos-corte-no-rodape.png](auditoria-mockup/cfg-05-comandos-corte-no-rodape.png)

#### CFG-28: "Pedir confirmação" forçado aparece apagado sem explicação
- Tela: Configurações > Comandos, comando com `sudo`
- Elemento: caixa "Pedir confirmação"
- Mockup: caixa marcada e desligada, rótulo na cor normal
- App: caixa e rótulo apagados; no comando "só colar" também apagado e desmarcado
- Severidade: detalhe
- Código: `settings_view.rs:519`

#### CFG-29: lista de escopo abre curta
- Tela: Configurações > Comandos, seletor de escopo
- Elemento: lista suspensa
- Mockup: seletor nativo com as 7 opções à vista
- App: lista de 6 linhas (até Quiosques); Servidores e Servidores / Docker só rolando, sem barra visível
- Severidade: detalhe
- Código: `settings_view.rs:332`

### Equipe (configurações)

#### CFG-30: cartões de equipe separados e mais altos
- Tela: Configurações > Equipe
- Elemento: lista de fontes
- Mockup: uma caixa só com borda #373b3b e divisória entre as fontes; cada fonte 68 px, texto 12 px; Sincronizar (103x24) e lixeira centrados na vertical
- App: um cartão por fonte com 20 px entre eles; cada um 96 px, texto 13 px; Sincronizar (28 px de altura) e lixeira alinhados no topo
- Severidade: visível
- Código: `settings_view.rs:338` (`team_ui`)
- Captura: [cfg-09-equipe-cartoes-e-lateral.png](auditoria-mockup/cfg-09-equipe-cartoes-e-lateral.png)

#### CFG-31: formulário "Adicionar catálogo da equipe" com larguras desiguais
- Tela: Configurações > Equipe > Adicionar catálogo da equipe…
- Elemento: campos
- Mockup: rótulos em 136 px, os quatro campos com 360 px; "Caminho ou URL" em mono; "Adicionar e sincronizar" primário ligado desde o início
- App: rótulos em cerca de 110 px; Nome com 280 px e os outros três com 320 px; marcador de exemplo do caminho em Inter; "Adicionar e sincronizar" tracejado e desligado até preencher
- Severidade: visível
- Código: `settings_view.rs:338`

#### CFG-32: "1 conexão" com zero conexões
- Tela: Configurações > Equipe, fonte recém-adicionada cuja sincronização falhou
- Elemento: linha de estado do cartão
- Mockup: "N conexões"
- App: "Ainda não sincronizado · 1 conexão" com `local.toml` vazio (0 conexões)
- Severidade: detalhe
- Código: `settings_view.rs:338`; texto em `locales/pt-BR/settings.ftl`

#### CFG-33: falha de sincronização aparece escurecida atrás da janela e cortada
- Tela: Configurações > Equipe, Sincronizar com arquivo inválido
- Elemento: aviso de erro
- Mockup: aviso (`toast`) por cima de tudo
- App: o erro sai na barra de estado, debaixo do véu da janela modal, cortado com reticências ("…TOML parse error at line 31, colum…"); o cartão não muda. O mesmo aviso ficou na barra depois de sincronizações com sucesso e reapareceu sobre o mural, tapando o estado "Mural: …"
- Severidade: visível
- Código: `main.rs:1319`, `notices.rs`

#### CFG-34: ponto amarelo e "N sem senha no seu cofre" ausentes (já registrado)
- Tela: Configurações > Equipe
- Elemento: linha de estado
- Mockup: "Sincronizado às 07:40 · 2 conexões · 1 sem senha no seu cofre" com ponto amarelo
- App: "Sincronizado às 16:12 · 2 conexões" com ponto verde
- Severidade: detalhe
- Código: `settings_view.rs:338`

### Atualizações, Privacidade, Diagnóstico, Sobre

#### CFG-35: Atualizações só tem uma nota (já registrado)
- Tela: Configurações > Atualizações
- Elemento: seção inteira
- Mockup: Verificação (caixa + dica), Quando, Canal, Instalado como, "Versão 0.1.0", caixa de estado, Novidades, "Baixar e instalar · 14,2 MB", "Pular esta versão", "Verificar agora"
- App: "Versão 0.1.0-dev" e "O shellview não consulta a rede para buscar atualizações. As versões novas ficam no GitHub Releases do projeto."
- Severidade: visível
- Código: `settings_view.rs:314`

#### CFG-36: Privacidade com outro conteúdo
- Tela: Configurações > Privacidade
- Elemento: seção inteira
- Mockup: caixa "Sem telemetria. O shellview não envia dados de uso." com a lista de acessos à rede, botão "Política de privacidade", caixas "Verificar atualizações no GitHub Releases" e "Testar as portas das máquinas do catálogo"
- App: uma frase solta e a tabela "Chaves de host salvas" (que o mockup não põe aqui); botões "Remover" com 16 px de altura, menores que o texto
- Severidade: visível
- Código: `settings_view.rs:318`, `settings_view.rs:855`
- Captura: [cfg-01-janela-alarga-privacidade.png](auditoria-mockup/cfg-01-janela-alarga-privacidade.png)

#### CFG-37: Diagnóstico sem pasta de logs, nível e pacote (já registrado)
- Tela: Configurações > Diagnóstico
- Elemento: seção inteira
- Mockup: "Pasta de logs" + Abrir, "Nível do log" (Normal/Detalhado) + dica, "Gerar pacote de diagnóstico…", "Restaurar configurações padrão…" em botão de perigo (texto e borda #e98b80)
- App: nota "O log vai para a saída de erro; RUST_LOG=debug…", título "Restaurar" e botão neutro com ícone de atualizar
- Severidade: visível
- Código: `settings_view.rs:322`, `settings_view.rs:251`

#### CFG-38: restaurar configurações é confirmado dentro da seção
- Tela: Configurações > Diagnóstico > Restaurar configurações padrão…
- Elemento: confirmação
- Mockup: janela própria de 420 px "Restaurar configurações padrão" com "Voltam ao padrão: tema, atalhos, layout, terminal, downloads, verificação de estado e atualização." e botões no rodapé
- App: texto e botões Cancelar/Restaurar aparecem dentro da seção; texto "Voltam ao padrão: tema, idioma, atalhos, layout, terminal, miniaturas, VNC e SSH."
- Severidade: visível
- Código: `settings_view.rs:251`

#### CFG-39: Sobre sem marca, dados de build, botões, caixa de telemetria e componentes
- Tela: Configurações > Sobre
- Elemento: seção inteira
- Mockup: marca de 32 px ao lado do nome em 16 px/600; Versão, Build, Canal, Formato, Sistema, Licença + "Ler o texto", Repositório; "Relatar um problema" e "Copiar informações para suporte…"; caixa "Sem telemetria"; "Componentes de terceiros" com 10 linhas
- App: nome em 13 px sem marca; só Versão, Licença e Repositório, em linhas de 40 px (mockup 21 px)
- Severidade: visível
- Código: `settings_view.rs:622`
- Captura: [cfg-08-sobre.png](auditoria-mockup/cfg-08-sobre.png)

### Editor de tema

#### CFG-40: "Criar tema…" pula a janela "Copiar de"
- Tela: Configurações > Aparência > Criar tema…
- Elemento: fluxo
- Mockup: janela de 420x154 "Criar tema" com "Copiar de" (lista dos temas) e "Criar e editar"; o editor abre com o nome "Escuro (cópia)"
- App: abre direto o editor com uma cópia do tema atual chamada "Escuro 2"
- Severidade: visível
- Código: `settings_view.rs:904`, `theme_editor.rs`
- Captura: [cfg-11-criar-tema-sem-dialogo.png](auditoria-mockup/cfg-11-criar-tema-sem-dialogo.png)

#### CFG-41: janela do editor 762x658 em vez de 760x540
- Tela: editor de tema
- Elemento: janela
- Mockup: 760x540 em (340,180), mesma caixa das Configurações
- App: 762x658 em (339,121); ao abrir a partir das Configurações (606 de altura) a janela muda de tamanho
- Severidade: visível
- Código: `theme_editor.rs:218`
- Captura: [cfg-10-editor-de-tema.png](auditoria-mockup/cfg-10-editor-de-tema.png)

#### CFG-42: lista de tokens com outros nomes, grupos e desenho
- Tela: editor de tema, coluna esquerda
- Elemento: lista
- Mockup: coluna de 340 px com divisória; grupos em maiúsculas 11 px (FUNDO E SUPERFÍCIES, TEXTO, ACENTO, ESTADOS, CONTORNOS, TERMINAL); linha de 21 px com amostra de 20 px, nome mono e hex alinhado à direita; linha escolhida com fundo #213738; nomes `bg`, `text-strong`, `border-strong`; inclui `term-bg`, `term-fg` e os 16 ANSI (46 linhas)
- App: grupos "Superfícies", "Linhas", "Texto" em 13 px; linha de 32 px com amostra de 14 px, hex colado ao nome; escolhida com moldura de botão; nomes `background`, `text_strong`, `border_strong`; token `scrim` e controle "Opacidade do véu" a mais; sem terminal nem ANSI (21 tokens)
- Severidade: visível
- Código: `theme_editor.rs:229`
- Captura: [cfg-10-editor-de-tema.png](auditoria-mockup/cfg-10-editor-de-tema.png)

#### CFG-43: seletor de cor é o do egui
- Tela: editor de tema, coluna direita
- Elemento: seletor de cor
- Mockup: quadro SV de 386x140, barra de matiz de 386 px com cursor, linha "Hex [#131717] R [19] G [23] B [23]" e amostra
- App: botões "U8", copiar, "R 19", "G 23", "B 23", amostra, quadro de 100x100, barra de matiz de 100 px e campo hex embaixo; sem cores recentes
- Severidade: visível
- Código: `theme_editor.rs` (uso de `egui::color_picker`)
- Captura: [cfg-10-editor-de-tema.png](auditoria-mockup/cfg-10-editor-de-tema.png)

#### CFG-44: prévia sem terminal e aviso de contraste diferente
- Tela: editor de tema
- Elemento: prévia e linha de contraste
- Mockup: prévia com "Estação 301 / 192.0.2.31 ● Ligado", linha de terminal `ops@est301:~$ tail app.log WARN ERROR`, "Fora do ar · Só SSH · Acento"; "● Todos os 30 pares passam do mínimo." em texto normal com ponto verde
- App: IP em verde com ponto, sem "Ligado" e sem terminal, "Destaque" no lugar de "Acento"; "Todos os 25 pares passam do mínimo." em verde sem ponto
- Severidade: detalhe
- Código: `theme_editor.rs`

### Temas

#### CFG-45: Alto contraste sem contorno nos itens da navegação
- Tela: Configurações no tema Alto contraste
- Elemento: itens da navegação, botão X
- Mockup: todo item com borda de 1 px #8c8c8c; selecionado com contorno de 2 px #4ff2f2 (linhas 70-71)
- App: itens sem borda; só o selecionado tem borda de 1 px
- Severidade: visível
- Código: `settings_view.rs:273`, `theme.rs`

### Executar em várias máquinas

#### CFG-46: nomes das máquinas centrados
- Tela: Executar em várias, passos 1 e 4
- Elemento: coluna do nome
- Mockup: nome alinhado à esquerda, 13 px/600, logo depois da caixa
- App: nome centrado na coluna ("Docker SSH" a 150 px da caixa)
- Severidade: visível
- Código: `multi_view.rs` (lista do passo 1 e `multiResults`)
- Captura: [cfg-12-varias-revisao.png](auditoria-mockup/cfg-12-varias-revisao.png)

#### CFG-47: campo de comando mais baixo e marcador sem mono
- Tela: Executar em várias, passo 2
- Elemento: área de texto
- Mockup: 86 px de altura, marcador "Ex.: df -h /" em JetBrains Mono no topo
- App: 64 px, marcador em Inter centrado na vertical; janela com 387 px (mockup 400)
- Severidade: detalhe
- Código: `multi_view.rs`

#### CFG-48: aviso de comando perigoso sem as palavras em destaque
- Tela: Executar em várias, passos 2 e 3
- Elemento: caixa de perigo
- Mockup: "Comando perigoso: contém `sudo`, `systemctl restart`." com cada palavra numa etiqueta `.code`; texto em peso normal
- App: "Comando perigoso: contém" em negrito e as palavras em mono sem etiqueta
- Severidade: detalhe
- Código: `multi_view.rs`

#### CFG-49: revisão sem coluna de rótulos e caixa do sudo sem respiro
- Tela: Executar em várias, passo 3
- Elemento: Ordem, Confirmar, caixa "Senha do sudo"
- Mockup: rótulos em 136 px (controles em x=183 da janela); caixa do sudo com 12 px de margem interna, título 13 px/600, campo Senha ocupando a largura (536 px); usuários em etiquetas `.code`
- App: controles colados ao rótulo (x=78); caixa do sudo com o conteúdo encostado na borda, título em peso normal, campo Senha de 240 px
- Severidade: visível
- Código: `multi_view.rs:793`, `multi_view.rs:814`
- Captura: [cfg-12-varias-revisao.png](auditoria-mockup/cfg-12-varias-revisao.png)

#### CFG-50: resumo do resultado à direita
- Tela: Executar em várias, passo 4
- Elemento: linha "2 ok, 0 com falha."
- Mockup: resumo à esquerda, botões "Repetir nas que falharam" e "Copiar relatório" à direita
- App: resumo encostado nos botões, tudo à direita
- Severidade: detalhe
- Código: `multi_view.rs`

#### CFG-51: rótulo do grupo sem espaços na barra
- Tela: Executar em várias, passo 1, "Escolher em"
- Elemento: seletor
- Mockup: "Grupo Filiais / Filial 117"
- App: "Grupo Servidores/Docker"
- Severidade: detalhe
- Código: `multi_view.rs`

### Mural

#### CFG-52: lista de "Abrir no mural" sem caixa e custo sem caixa
- Tela: Abrir no mural
- Elemento: lista de telas e estimativa
- Mockup: lista dentro de caixa com borda, linhas de 24 px, caixas marcadas preenchidas com o acento; estimativa dentro de caixa com borda; "Taxa" com seletor em x=193; janela 480x485
- App: linhas soltas de 32 px sem borda; estimativa em texto solto; seletor colado ao rótulo; janela 482x499 (543 com o aviso de fora do ar)
- Severidade: visível
- Código: `wall.rs:888`
- Captura: [cfg-13-abrir-no-mural.png](auditoria-mockup/cfg-13-abrir-no-mural.png)

#### CFG-53: cabeçalho do mural com fundo de superfície
- Tela: aba Mural
- Elemento: barra "Mural · N telas · Taxa"
- Mockup: fundo `--bg` #131717, seletor de taxa de 24 px
- App: fundo #232727, seletor de 28 px
- Severidade: detalhe
- Código: `wall.rs:328`

### Equipe (lateral, menus, conflito)

#### CFG-54: cadeado do grupo somente leitura longe do nome
- Tela: lateral, "Equipe: Suporte N2" > Filial Norte
- Elemento: cadeado
- Mockup: logo depois do nome do grupo
- App: à direita, junto do contador
- Severidade: detalhe
- Código: `catalog_view.rs` (árvore da equipe)
- Captura: [cfg-09-equipe-cartoes-e-lateral.png](auditoria-mockup/cfg-09-equipe-cartoes-e-lateral.png)

#### CFG-55: menus da equipe com título e rodapé diferentes
- Tela: menu do grupo e da conexão da equipe
- Elemento: título, itens, nota final
- Mockup: título em maiúsculas 11 px ("SUPORTE N2 / FILIAL NORTE"), itens de 28 px em peso normal, nota "Somente leitura." recuada sob os itens; "Abrir" com "Enter" à direita
- App: título em caixa normal 13 px, itens de 32 px em negrito, nota sem recuo; sem "Enter"
- Severidade: detalhe
- Código: `catalog_view.rs`, `components.rs` (menu)

#### CFG-56: título do catálogo da equipe sem "somente leitura"
- Tela: catálogo filtrado em Suporte N2 / Filial Norte
- Elemento: título
- Mockup: "Suporte N2 / Filial Norte" em 18 px/600, cadeado + "somente leitura", "2 de 18"
- App: "Suporte N2 / Filial Norte" em 13 px, "2 de 20", sem cadeado nem "somente leitura"
- Severidade: visível
- Código: `catalog_view.rs`

#### CFG-57: janela de conflito com 522 px
- Tela: Conflito em Gateway do escritório
- Elemento: janela e rodapé
- Mockup: 480x245; rodapé quebra em duas linhas ("Manter a minha" embaixo); linhas "Sua versão"/"Da equipe" a cada 21 px em 12 px
- App: 522x238; os três botões numa linha; texto do corpo quebra em 480 px e sobra vazio à direita; linhas a cada 36 px em 13 px
- Severidade: detalhe
- Código: `main.rs:1681`

### Fora da área

- Menu de grupo pessoal sem ícones e sem "Abrir todas", "Verificar estado do grupo", "Abrir mural do grupo" (já registrado no HANDOFF).
- Título do catálogo ("Todas as conexões") em 13 px; mockup 18 px/600.
- Marca do app no topo da lateral é só texto; mockup tem o símbolo de barras.
- Botão "Nova conexão" sem a seta de opções ao lado.
- Aviso antigo na barra de estado volta a aparecer cortado à esquerda (texto começa no meio do caminho) depois de fechar outras janelas.
- Conexão só VNC da equipe aparece "Fora do ar"/"Não verificado" (já registrado).

### Conferido e igual

- Os 20 tokens de cor e o véu dos cinco temas: `theme.rs:248-335` iguais às linhas 26-80 do mockup; pixel na tela igual para superfície, borda forte e fundo sob o véu nos cinco temas (ex.: Dracula #2f3241, #9a9fc6).
- Cores de grupo do Alto contraste e do Dracula (código).
- Janela Configurações: borda #6c7171, cabeçalho de 44 px, título 14 px/600, ícone e X.
- Executar em várias: largura 762, alturas por passo (292, 387, 573, 293 contra 289, 400, 574, 291), barra de passos, textos, botões do rodapé, estados do botão Executar, resultado real em duas máquinas Docker (falha 127 e "não executado" com "Parar na primeira falha").
- Mural: aba "Mural · 3", resumo "3 telas · 0 ao vivo · 3 conectando · limite 9", "cerca de 75 KB/s", "+ Tela", "Fechar o mural", cabeçalho das células, estados Conectando e Sem resposta com "Tentar de novo".
- Equipe: cabeçalho "Equipe: nome", hora mono, botão sincronizar, textos do menu do grupo e da conexão somente leitura, textos da janela de conflito, sincronização de pasta (2 conexões recebidas) e conflito real.
- Textos da seção Comandos e da nota da seção Equipe.
- Em 1024 px a janela Configurações fica centrada e inteira (762 px).

### Não verificado

- "Confirmar o comando" (precisa de sessão SSH aberta; fora do tempo). Só no código: `main.rs:783`.
- Mural com VNC real (containers não subidos): células ao vivo, ampliar, tirar uma tela, troca de taxa, menu "+ Tela".
- Editor de tema: salvar, excluir, duplicar, exportar, falha de contraste ao vivo, cores recentes.
- Importar tema e "Abrir a pasta": dependem de seletor de arquivo do sistema, sem gerenciador de janelas no Xvfb.
- Restaurar configurações e layout até o fim (aviso com Desfazer); só a confirmação foi vista.
- Tab e foco inicial nas janelas; hover e pressionado dos controles.
- "Copiar para o meu catálogo" executado; fonte de equipe do tipo git; remover equipe.
- Editor de tema, Executar em várias e Mural em 1024 e 720 px (só Configurações foi redimensionada).
- Temas Nord e Dracula: só pixels amostrados, sem comparação visual de tela inteira.

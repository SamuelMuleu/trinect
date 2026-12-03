# Avaliação de UX e UI do shellview

Auditoria de 29/11/2026 sobre `docs/mockup/shellview.html` (commit `95d559b`), com proposta de sistema de design e identidade. Em 29/11/2026 a proposta foi aplicada no próprio `docs/mockup/shellview.html`, com a direção A da marca escolhida pelo dono; os 54 achados estão resolvidos nele (última coluna das tabelas da seção 3; medição na seção 9).

## 1. Resumo executivo

A arquitetura do mockup está certa e não precisa ser refeita: lateral de grupos, abas de sessão, catálogo em Grade e Lista, sessão em três colunas, barra de lote, verificação explícita de estado. Os fluxos longos (executar em várias, importar do `~/.ssh/config`, conflito de catálogo da equipe) têm revisão antes de agir e texto claro.

Os problemas estão em quatro frentes:

1. **Legibilidade no tema claro e no Nord.** Em Grade, Lista e sessão, 47 combinações de elemento, cor e fundo ficam abaixo de 4,5:1 no claro, 21 no Nord e 14 no escuro. O prompt do terminal no tema claro tem 1,93:1 e os selos SFTP e SSH, 2,20:1 e 1,85:1.
2. **Altura gasta com barras na sessão.** A tela remota começa 158 px abaixo do topo da janela e, em 1440×900, a coluna VNC fica com 442 px de largura: uma tela de 800×600 aparece em 426×320, com 53% da escala.
3. **Teclado e foco.** Não há anel de foco desenhado, 38 elementos clicáveis da tela inicial são `div` sem foco (abas, peças da grade, linhas, grupos) e as janelas não prendem o Tab nem devolvem o foco ao fechar.
4. **Estados que faltam.** Não existe tela para conexão que falha ao abrir (senha errada, tempo esgotado, host inalcançável), para catálogo sem nenhuma conexão, nem para alteração não salva: clicar fora do editor ou teclar Esc descarta o que foi digitado.

Somam-se inconsistências de acabamento: 6 tamanhos de fonte entre 10 e 15 px (o de 11 px é o mais usado), 8 alturas de controle, 7 raios, 10 larguras de janela, rótulos ora em minúsculas ora com inicial maiúscula, e o acento índigo igual à cor do serviço VNC e à cor de grupo "indigo".

Recomendação: manter a estrutura, trocar a camada visual pelo sistema da seção 5 e aplicar as dez mudanças da seção 7. O redesign proposto é um reestilo com reorganização da sessão, não uma arquitetura nova. Ele zera as falhas de contraste nos três temas (7 telas por tema medidas), dá à tela remota 739×554 px na mesma janela (3,0 vezes a área) e usa só retângulo, traço e texto.

Identidade: três barras verticais de larguras X, 3X e 2X, que são a sessão SFTP, VNC e SSH, com o nome em minúsculas e paleta neutra com acento ciano-petróleo. Manual em `docs/marca/manual/index.html`; premissas e as duas direções alternativas em `docs/marca/premissas.md`. O dono escolheu a direção A em 29/11/2026.

## 2. Método e limites

- Leitura do CSS inteiro (linhas 22 a 611), do HTML e das funções de desenho, teclado, janelas, avisos e configurações do mockup. As funções de SFTP, mural, encaminhamentos e catálogo da equipe foram lidas por assinatura e conferidas na tela, não linha a linha.
- 20 capturas em 1440×900 com Chrome headless; as citadas estão em `docs/ux/capturas/`. `atual-*` mostram o mockup auditado (`95d559b`); `novo-*` mostram o mockup principal depois da unificação.
- Contraste WCAG 2.x medido por script sobre o texto desenhado (cor calculada contra o fundo efetivo, com opacidade), nos três temas, em Grade, Lista e sessão. As telas simuladas do VNC ficaram de fora.
- Censo de tamanho de fonte, peso, raio e altura de controle sobre os elementos visíveis.

Não verificado: leitor de tela real, escala de interface em 90% e 125%, monitores de alta densidade, o comportamento do `egui` com as fontes embutidas, e o mural, a janela destacada e o passo 2 a 4 de "executar em várias" além da leitura do código.

Gravidade: **bloqueia** impede a tarefa ou causa perda de dado ou risco de segurança; **atrapalha** custa tempo ou erro em uso diário; **polimento** é inconsistência visível sem custo direto.

## 3. Achados

### 3.1 Global

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| G1 | Texto de apoio (`--text-weak`) abaixo de 4,5:1 fora do tema escuro. Claro: `#6b7482` sobre `--panel` 4,07, sobre `--bg` 4,37, sobre `--hover` 3,88. Nord: `#9aa4b8` sobre `--surface` 4,01, sobre `--raised` 3,44, sobre `--hover` 2,94. Atinge contadores, host, último acesso, títulos de coluna, barra de status. | atrapalha | `weak` novo: `#5c6161` (claro, 5,78 no painel), `#c0c8d5` (Nord, 4,65 no hover), `#a6acac` (escuro, 5,11 no hover). Tabela na seção 5.4.  Tokens `--text-weak` da seção 5.4 nos três temas; a medição da seção 9 não acha texto abaixo de 4,5:1. |
| G2 | Cores de serviço e de terminal são fixas e não mudam com o tema (`--c-*`, linha 96). No claro: selo SSH `#3ecf8e` 1,85, SFTP `#22b8cf` 2,20, VNC `#6d7cff` 3,25; prompt do terminal 1,93; link de IP 2,30. Captura `atual-06-sessao-claro.png`. | bloqueia (tema claro) | Serviço deixa de ter cor: é identificado por posição, rótulo e ícone. O terminal usa a paleta ANSI do tema (seção 5.4).  Serviço sem cor (símbolo de três barras); o terminal usa as cores de estado do tema ou a paleta ANSI ajustada do claro. |
| G3 | O acento `#6d7cff` é o mesmo valor de `--svc-vnc` e de `--c-indigo`. Seleção, coluna VNC ligada, selo VNC e o grupo "Filiais" têm a mesma cor com três significados. | atrapalha | Acento próprio (ciano-petróleo), serviços sem cor, cores de grupo só no quadrado de 10 px.  Acento ciano-petróleo só em seleção, foco e ação principal; cor de grupo só no quadrado de 10 px. |
| G4 | Rótulo do botão principal com 3,51:1 no escuro (`#ffffff` sobre `#6d7cff`, "Nova conexão" e "Conectar"). | atrapalha | No escuro o botão principal é claro com texto escuro: `#131717` sobre `#88c8c9`, 9,59:1.  Botão principal em `--accent-fill` com `--on-accent`. |
| G5 | Contorno de campo e de controle invisível como limite: `--border` contra `--bg` dá 1,43 (escuro), 1,25 (claro), 1,45 (Nord); `--border-strong` chega a 1,87. O mínimo para limite de controle é 3:1. | atrapalha | Divisória decorativa continua fraca; campo, caixa de seleção e botão contornado usam `border_strong` novo (3,05 a 4,29).  Campo, grupo segmentado e trio de colunas com `--border-strong`; campo desligado com o mesmo contorno, tracejado. |
| G6 | Seis tamanhos de fonte em 5 px de faixa: 10, 11, 12, 13, 14 e 15. Na Lista, 103 trechos em 11 px e 59 em 10 px contra 32 em 13 px: a maior parte do texto está abaixo do tamanho base. | atrapalha | Quatro passos: 11 (rótulo de seção), 12 (apoio, mono), 13 (base), 16 (título de tela). 14 só para o nome da sessão. Nada em 10.  Texto em 11 (rótulo de seção e de menu), 12, 13, 14 e 16; nada em 10 nem 15. |
| G7 | Oito alturas de controle (13, 16, 18, 19, 22, 24, 26, 30) e sete raios (3, 4, 6, 8, 9, 11 px e 50%). | polimento | Duas alturas: 28 no app, 24 nas barras de coluna. Raio 4 em tudo, 6 em janela e menu, 2 no quadrado de grupo, círculo só no ponto de estado.  Controles de 28 e 24, linha de 28, árvore de 24; raio 4, 6 em janela e menu, 2 no quadrado de grupo. |
| G8 | Rótulos de botão sem padrão de caixa: "+ pasta", "enviar", "limpar", "cancelar", "repetir", "log" ao lado de "Comandos", "Teclas", "Ajustar", "Desconectar". "+ Grupo" usa o caractere "+" e "Nova conexão" usa ícone. | polimento | Só a primeira letra maiúscula em todo rótulo; "+" sempre como ícone.  Inicial maiúscula em todo rótulo (Limpar, Cancelar, Repetir, Log, Nova pasta); "+" só como ícone. |
| G9 | Um ícone, dois significados: os controles deslizantes servem a "Configurações" e a "Opções desta sessão"; o olho é "Mostrar arquivos ocultos" no SFTP e "Só ver" no VNC; o prompt é o logo, a coluna SSH e o bloco "Sem tela". | atrapalha | Engrenagem para configurações, deslizantes só para opções da sessão; "ocultos" vai para o menu "…" do SFTP; o logo deixa de ser o prompt.  Engrenagem para Configurações, deslizantes para opções da sessão, ocultos no menu "…" do SFTP; ícones próprios para mural, tela cheia, maximizar, abrir, importar, exportar, permissões e teste. |
| G10 | 111 atributos `title`. Informação necessária só aparece na dica: o que é o túnel, o que faz "Verificar estado", por que um botão está desligado. Dica não aparece no teclado nem em toque. | atrapalha | Dica só repete ou acrescenta atalho. O que explica risco ou estado vira texto visível (linha de apoio, aviso na própria tela).  Risco e estado em texto visível: "VNC pelo túnel SSH" ou "VNC direto, sem cifra", "via salto", "verificado há N min", "sem senha", "somente leitura"; dica repete o rótulo ou dá o atalho. |
| G11 | Avisos somem em 3,2 s (7 s com ação), no máximo 2, e nenhum é de erro: o tipo `err` existe em `toast` e nenhuma chamada o usa. Confirmações triviais ("Conectado a X", "Lista atualizada", "Pasta criada") usam o mesmo canal. | atrapalha | Aviso temporário só para o que tem "Desfazer". Sucesso óbvio não avisa. Erro nunca some sozinho: fica na tela onde aconteceu.  Aviso temporário só com Desfazer ou informação de passagem; erro usa o tipo `err` e fica até ser fechado; sucesso óbvio não avisa. |
| G12 | Voz irregular: "Parei após 5 tentativas" em primeira pessoa; o resto é impessoal. "Via (jump host)" mistura idiomas; "Agent" sem tradução. | polimento | Impessoal sempre ("Parou após 5 tentativas"). "Salto (jump host)" na primeira ocorrência e "salto" depois; "Agente SSH".  "Parou após 5 tentativas", "Salto (jump host)", "Agente SSH". |
| G13 | A barra de status mostra a mesma dica de atalhos o tempo todo e nada do contexto. | polimento | Esquerda: estado do que está em foco. Direita: dados da coluna ativa (resolução e codificação do VNC, tecla que libera o teclado).  Esquerda: estado da sessão ou da seleção. Direita: resolução, codificação e tecla de liberar quando a coluna VNC aparece. |

### 3.2 Catálogo

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| C1 | A Grade não tem tamanho único: peça sem tela tem miniatura de 52 px de altura e as demais usam 4:3 (`.tile.noscreen .thumb`, linha 269). Na primeira fileira de `atual-01-catalogo-grade-escuro.png` há três alturas diferentes. | atrapalha | Toda peça com a mesma altura. Sem imagem, a área mostra `usuario@host` em mono e "Terminal e arquivos, sem tela". Captura `novo-grade-escuro.png`.  Peça de altura única; sem tela, a área mostra `usuario@host` e "Terminal e arquivos, sem tela". |
| C2 | Estado verificado e data da imagem ficam sobre a miniatura (`.state-chip`, `.snap-when`) e cobrem o canto da tela guardada, que é a informação da peça. | atrapalha | Estado e data vão para a segunda linha do rodapé da peça. Nada sobre a imagem.  Estado ou data da imagem na segunda linha do rodapé; nada sobre a imagem. |
| C3 | "Verificar estado" aparece em negrito em todo cabeçalho de grupo: 7 vezes na Lista, com o mesmo peso do nome do grupo (`atual-02-catalogo-lista-escuro.png`). | polimento | Botão discreto (sem fundo, peso normal), resumo da última verificação à esquerda dele.  Botão discreto de peso 500, com o resumo da última verificação à esquerda. |
| C4 | Resultado de verificação envelhecido some: "ligado há 25 min" a 2,46:1 (escuro), 2,05 (claro), 2,57 (Nord), com opacidade 0,55. | atrapalha | O texto fica legível e diz a idade: "verificado há 25 min". Envelhecer não é esmaecer.  Resultado envelhecido com a mesma cor e "verificado há 25 min". |
| C5 | Selo de serviço ausente a 2,04:1 (escuro) e 1,77 (claro). Quem tem baixa visão não sabe se o selo existe. | polimento | Grade: desenho de três barras, cheia ou vazada. Lista: `SFTP VNC SSH` em mono, com pontos no lugar do que falta.  Símbolo de três barras, cheia ou vazada, na Grade e na Lista, com dica e `aria-label` por extenso (decisão do dono no lugar do texto mono). |
| C6 | Dois campos de texto na mesma barra: busca (340 px) e conexão rápida (210 px), cada um com botão próprio. Dois botões principais lado a lado ("Conectar" e "Nova conexão"). | atrapalha | Um campo só. Ao digitar `usuario@host` ou um IP, a primeira linha do resultado é "Conectar a … sem salvar" e Enter abre. Captura `novo-rapida.png`. Um botão principal por tela.  Um campo: `usuario@host`, `host` ou `host:porta` vira a primeira opção "Conectar a … sem salvar" e Enter abre; um botão principal. |
| C7 | Na Lista, a coluna "Tags" mistura o selo "via bastiao-filial117" com as tags, e o estado verificado entra na coluna "Nome" em cinza. | polimento | Coluna "Estado" própria; "via" ao lado do host, que é o que ele qualifica.  Coluna Estado própria; "via" ao lado do host. |
| C8 | Seleção em lote: cada linha selecionada mostra o próprio botão "Abrir" e a barra flutuante mostra outro. A barra tem 7 ações e cobre as duas últimas linhas visíveis (`atual-16-selecao-lote.png`). | atrapalha | Com mais de uma selecionada, some o "Abrir" da linha. A barra reserva a altura dela no fim da lista; ações raras (Tags, Favoritar) vão para "…".  Com mais de uma selecionada some o Abrir da linha e da peça; a barra reserva a altura dela; Tags e Favoritar no "…". |
| C9 | Catálogo vazio usa o texto de busca vazia ("Mude a busca ou escolha outro grupo"). Não existe primeira execução. | atrapalha | Estado próprio: "Nenhuma conexão aqui", com "Nova conexão" e "Importar do ~/.ssh/config…".  "Nenhuma conexão aqui" com Nova conexão e Importar do ~/.ssh/config; busca sem resultado tem texto próprio. |
| C10 | O botão "+" ao lado das abas tem a dica "Nova sessão: volta ao catálogo". O sinal de mais leva para outra tela em vez de criar. | polimento | Remover. A aba "Catálogo" já faz isso e `Ctrl+K` leva à busca.  Botão "+" das abas removido. |
| C11 | Caixa de seleção nativa branca em cada linha da Lista, 16×13 px, mais alta em contraste que o nome da conexão. | polimento | Seleção por clique, `Ctrl+clique` e `Shift+clique` (já existem). Caixa só aparece ao passar o cursor ou com seleção ativa, desenhada com tokens.  Caixa desenhada com tokens, só ao passar o cursor, com foco ou com seleção ativa. |

### 3.3 Sessão

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| S1 | Quatro barras empilhadas antes do conteúdo: abas 38, cabeçalho 44, título da coluna 34, ferramentas 42 = 158 px. O SFTP ainda soma a linha do caminho (32). Captura `atual-05-sessao-escuro.png`. | atrapalha | Uma barra de 32 por coluna com título, ferramentas e minimizar. Total 108 px (36 + 40 + 32).  Abas 36 + cabeçalho 40 + barra da coluna 32 = 108 px. |
| S2 | A lateral do catálogo (248 px) fica aberta na sessão. Em 1440 px a coluna VNC tem 442 px e a tela de 800×600 cai para 426×320. | atrapalha | Na sessão a lateral fecha sozinha; `Ctrl+B` e um botão antes das abas trazem de volta. A tela passa a 739×554. Captura `novo-sessao-escuro.png`.  Lateral fechada na sessão; Ctrl+B e o botão antes das abas reabrem; 800×600 aparece em 738×554. |
| S3 | Mostrar e esconder coluna tem dois controles: o trio SFTP, VNC, SSH no cabeçalho e o "–" de cada coluna, além da faixa minimizada. | polimento | Fica o trio no cabeçalho como estado (ligado, desligado) e a faixa para reabrir; o "–" continua por ser o gesto local. Os três com a mesma dica e o mesmo nome.  Trio no cabeçalho com `aria-pressed`; trio, faixa e "–" usam o nome "coluna SFTP/VNC/SSH". |
| S4 | Transferência com erro: barra vermelha sem texto do motivo visível; o painel tem 190 px fixos e corta o terceiro item. | atrapalha | Linha de estado por item ("Falhou: permissão negada em /var/log/sync.log") e resumo no título ("1 em andamento, 1 com erro"). Altura pelo conteúdo, até um terço da coluna.  "Falhou: permissão negada em …" escrito na linha, resumo no título, altura pelo conteúdo até um terço da coluna. |
| S5 | Abas de terminal em linha própria abaixo do título da coluna SSH. | polimento | As abas de terminal ficam na barra da coluna.  Abas de terminal na barra da coluna SSH. |
| S6 | "Desconectar" em vermelho, com ícone, à direita, sempre visível, ao lado do botão de opções. No Nord o rótulo tem 2,11:1. | atrapalha | Texto sem ícone, na cor de perigo com 4,71:1 ou mais, e confirmação só se houver transferência ou processo em andamento (o mockup já confirma).  Texto sem ícone, contorno e texto `--danger`; pergunta só com processo ou transferência em andamento. |
| S7 | Queda de conexão tem faixa de aviso boa, mas a única saída é "Reconectar agora". | polimento | Acrescentar "Parar" para cancelar as tentativas. Texto em duas partes: o que houve em negrito, o que foi preservado depois.  "Conexão perdida" em negrito, o que foi mantido depois, "Reconectar agora" e "Parar". |
| S8 | Falha ao abrir não tem tela. `connectingHtml` só mostra os passos enquanto conecta; não há caminho de erro de autenticação, tempo esgotado ou host inalcançável. | bloqueia | Tela de falha na própria aba: passos com o que deu certo e o que falhou, a mensagem do SSH copiável, uma frase de orientação e "Tentar de novo", "Editar conexão", "Copiar detalhes". Captura `novo-erro.png`.  Tela de falha na aba com passos, mensagem do SSH copiável, orientação, "Tentar de novo", "Editar conexão" e "Copiar detalhes" (Estação 303 e Estação 501 simulam). |
| S9 | Divisor entre colunas tem 1 px visível com 1,43:1 de contraste; a área de arraste tem 5 px. | polimento | Linha de 1 px na cor `border`, área de arraste de 8 px, cursor de redimensionar e realce no acento ao passar.  Linha de 1 px, área de arraste de 9 px, acento ao passar e no foco; setas mudam a largura. |
| S10 | Dados do VNC ("800×600 · Tight · JPEG 6") ocupam o título da coluna, disputando espaço com os botões. | polimento | Vão para a barra de status quando a coluna VNC está visível.  Dados do VNC na barra de status. |

### 3.4 Editor de conexão

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| E1 | Clique fora da janela ou Esc fecha o editor sem perguntar (`modal`, linha 3006; tratador de teclado, linha 3521). Um formulário de 15 campos se perde num clique errado. | bloqueia | Com alteração pendente, fechar mostra "Há alterações não salvas" com "Descartar" no rodapé. Clique fora não fecha janela com formulário.  Esc, × e Cancelar com alteração mostram "Há alterações não salvas" com Descartar em foco; clique fora não fecha janela com formulário. |
| E2 | Formulário único com rolagem: campos gerais, serviços, SSH, VNC e encaminhamentos. Em 900 px de altura a seção "Encaminhamentos" começa cortada pelo rodapé (`atual-09-editor.png`). | atrapalha | Mesma casca das configurações: seções à esquerda (Geral, SSH e SFTP, Portas, VNC), uma por vez, sem rolagem. Só aparecem as seções dos serviços marcados. Captura `novo-editor-ssh.png`.  Seções Geral, SSH e SFTP, Portas e VNC, uma por vez, só as dos serviços marcados, em 760×540 sem rolagem. |
| E3 | Duas grades de rótulo desalinhadas: a de fora começa em 455 px e os campos em 575; dentro do bloco SSH, 468 e 588. | polimento | Uma coluna de rótulo de 136 px em todo o editor.  Coluna de rótulo de 136 px em todo formulário. |
| E4 | Credencial herdada do grupo: os campos Usuário e Arquivo da chave continuam editáveis na aparência, abaixo do aviso de herança. | atrapalha | Campos herdados ficam desligados até marcar "Usar outra credencial só nesta conexão".  Usuário, autenticação, chave e salto desligados até marcar "Usar outra credencial só nesta conexão". |
| E5 | Validação só por aviso temporário ("Informe o host para testar"). O campo não é marcado. | atrapalha | Erro abaixo do campo, borda na cor de perigo, `aria-invalid`, e o foco vai para o primeiro campo com erro.  Erro abaixo do campo, borda `--danger`, `aria-invalid`, foco no campo e na seção dele; campo obrigatório nunca usa o balão do navegador. |
| E6 | Quatro botões no rodapé com pesos próximos: "Testar conexão", "Cancelar", "Salvar", "Salvar e conectar". | polimento | "Testar conexão" à esquerda, separado; à direita, Cancelar, Salvar e o principal. Já está assim; falta só o resultado do teste aparecer no rodapé, não em aviso.  Resultado do teste por serviço no rodapé, ao lado de "Testar conexão". |

### 3.5 Configurações

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| K1 | A seção "Dados" junta arquivo do catálogo, catálogos da equipe, formulário de novo catálogo e importação: três rolagens de conteúdo (`atual-12-config-dados.png`). "Grade" tem duas opções. | polimento | "Equipe" vira seção própria; o formulário de novo catálogo abre por botão. "Grade" vira "Catálogo" e recebe "Reabrir as abas da última vez".  Seção Equipe própria, formulário atrás de botão; "Grade" virou "Catálogo" com "Reabrir as abas da última vez". |
| K2 | Cartão "Sistema" entre os temas mostra uma mistura de claro e escuro que não é um tema. | polimento | Três cartões (Escuro, Claro, Nord) e uma caixa "Acompanhar o tema do sistema".  Três cartões e "Acompanhar o tema do sistema". |
| K3 | Configurações sem atalho; `Ctrl+T` e `Ctrl+N` fazem a mesma coisa. | polimento | `Ctrl+,` abre as configurações. `Ctrl+N` nova conexão; `Ctrl+T` fica livre para novo terminal na coluna SSH.  `Ctrl+,` configurações, `Ctrl+N` nova conexão, `Ctrl+T` novo terminal na coluna SSH. |
| K4 | Dez larguras de janela (400 a 820 px) mais a de 760. `style.rs` já define quatro. | polimento | Três: 420 (confirmação), 480 (formulário curto), 760×540 (editor e configurações).  Três larguras: 420, 480 e 760 (760×540 no editor e nas configurações). |

### 3.6 Janelas e confirmações

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| D1 | "Chave de host desconhecida" abre com o foco em "Confiar e conectar" (linha 3117): um Enter aceita uma chave que ninguém leu. Captura `atual-17-conectando.png`. | bloqueia | Foco inicial em "Cancelar". "Confiar e conectar" não é o botão padrão do Enter. Mostrar tipo da chave e impressão digital em mono selecionável (já mostra).  Foco inicial em Cancelar; "Confiar e conectar" não é o botão principal; a conexão rápida passa pela mesma janela. |
| D2 | Nenhuma janela prende o Tab nem devolve o foco ao elemento que a abriu (`closeModal` só limpa a camada). | atrapalha | Tab circula dentro da janela; ao fechar, o foco volta ao botão ou à linha de origem.  Tab circula dentro da janela; ao fechar janela ou menu, o foco volta a quem abriu. |
| D3 | Ação destrutiva e ação principal usam o mesmo desenho de botão cheio em janelas diferentes. | polimento | Destrutiva: contorno e texto na cor de perigo, nunca cheio; o cheio fica para a ação segura.  Destrutiva com contorno e texto de perigo em toda janela e na barra de lote. |

### 3.7 Teclado e acessibilidade

| # | Achado e evidência | Gravidade | Solução | Resolvido no mockup principal |
| --- | --- | --- | --- | --- |
| A1 | Não há estilo de foco: 3 regras `:focus` no CSS, nenhuma `:focus-visible`. O campo troca a cor de 1 px de borda (3,77:1 entre os dois estados no escuro). `style.rs` já tem `STROKE_FOCUS = 2.0`. | bloqueia (teclado) | Anel de 2 px no acento, 1 px afastado, igual em todo controle. No `egui`: `visuals.selection.stroke` e traço de foco dos widgets.  `:focus-visible` com anel de 2 px no acento, afastado 1 px. |
| A2 | 38 elementos com clique e sem foco na tela inicial: abas de sessão, peças, linhas, grupos da lateral, cabeçalhos de grupo, faixas de coluna minimizada. O Tab pula todos. | bloqueia (teclado) | Cada um é um controle com foco. No `egui`, `Sense::click()` com `ui.interact` e `request_focus`.  Abas, peças, linhas, grupos, cabeçalhos de seção, faixas, abas de terminal, árvore do SFTP e divisor recebem foco; Enter e espaço ativam. |
| A3 | As setas movem a seleção do catálogo sem mover o foco: quem usa Tab e setas vê dois cursores. | atrapalha | Seleção segue o foco. Setas na grade em duas dimensões, Enter abre, F2 edita, Delete exclui.  Setas movem foco e seleção juntos, grade em 2D; um item por vez na ordem do Tab. |
| A4 | Ordem de tabulação na sessão começa pela lateral inteira (nav, grupos, equipes) antes de chegar às colunas. | atrapalha | Com a lateral fechada na sessão, a ordem é abas, cabeçalho, SFTP, VNC, SSH. `F6` alterna entre as três colunas.  Com a lateral fechada a ordem é abas, cabeçalho, SFTP, VNC, SSH; F6 passa entre colunas. |
| A5 | Estado só por cor no ponto das abas (verde, âmbar pulsando) e no ponto ao lado do nome. | atrapalha | Ponto mais palavra no cabeçalho ("Conectada", "Reconectando", "Não conectou"); na aba, a dica repete o estado.  Ponto e palavra no cabeçalho e no estado da conexão; na aba, dica e nome acessível dizem o estado. |
| A6 | Botões só de ícone dependem de `title`; nenhum `aria-label` no arquivo. | polimento | Nome acessível em todo botão de ícone. No `egui`, `on_hover_text` mais `widget_info` com rótulo para o AccessKit.  Todo botão de ícone recebe `aria-label` da dica; serviços com `role="img"`. |
| A7 | Alvos pequenos: fechar aba 18×18, fechar terminal 16×16, estrela 22×22, caixa de seleção 16×13. | polimento | Mínimo de 24×24 para todo alvo, com o desenho menor dentro.  Fechar aba e terminal, estrela, caixa e cor de grupo com 24×24. |

## 4. Identidade

O mockup não tem marca: o quadrado índigo com `>_` é o ícone genérico de terminal e reaparece na coluna SSH e nas peças sem tela (G9).

Proposta, feita com a skill `marca` e registrada em `docs/marca/`:

- **Símbolo.** Três barras verticais de largura X, 3X e 2X, separadas por X, em 8X por 8X. É a sessão do produto: SFTP estreita, VNC larga, SSH média. A 16 px X vale 2 px e os dois vãos continuam abertos. No `egui` são três `rect_filled`.
- **Nome.** `shellview` em minúsculas, desenhado com o mesmo traço X, hastes de 8X e altura de x de 5X.
- **Cor.** Paleta neutra com um acento. O logo é quase preto no claro e branco no escuro. O ciano-petróleo `#0f8b8d` (OKLCH 0,58 0,096 197) dá origem à rampa de acento: fica a 47 graus do verde de "ligado" e a 48 do azul dos vizinhos de categoria.
- **Regras.** O ciano marca seleção, foco e ação principal; tudo sai da barra X; estado tem texto, não só cor.
- **Tipografia.** Inter para a interface e JetBrains Mono para terminal e tudo que se copia. Ambas OFL-1.1, embutidas no binário.
- **Uso do símbolo na interface.** O indicador de serviços de cada conexão é o próprio símbolo: barra cheia para serviço cadastrado, vazada para ausente.

Pranchas: `capturas/marca-direcoes.png` (três direções) e `capturas/marca-simbolos.png` (três símbolos). As alternativas são a B, brutalista de terminal em laranja, e a C, geométrica em índigo. Recomendo a A pelos motivos em `docs/marca/premissas.md`. `python3 docs/marca/scripts/conferir_tudo.py` sai com 0: 25 pares de contraste, 50 medições.

## 5. Sistema de design proposto

Tudo abaixo está aplicado em `docs/mockup/shellview.html` e mapeado para `crates/shellview/src/style.rs` e `theme.rs`. Nenhum código Rust foi alterado.

### 5.1 Espaçamento

Grade de 4, que é 2X da marca.

| Token novo | Valor | Substitui em `style.rs` | Uso |
| --- | --- | --- | --- |
| `SPACE_1` | 4 | `SPACE_XS` | entre ícone e rótulo, entre botões de uma barra |
| `SPACE_2` | 8 | `SPACE_S` (6), `SPACE_M` (8) | margem interna de barra e de lista, vão de formulário |
| `SPACE_3` | 12 | `SPACE_L` (10), `SPACE_XL` (12) | margem de painel, vão entre peças da grade |
| `SPACE_4` | 16 | `SPACE_SECTION` (14) | margem do conteúdo, entre blocos |
| `SPACE_6` | 24 | novo | margem interna de janela |
| `SPACE_EMPTY` | 64 | 40 | acima de mensagem de lista vazia |

`item_spacing` passa de `(8, 3)` para `(8, 4)` e `button_padding` de `(8, 2)` para `(10, 5)`, o que dá 28 de altura com texto de 13. `window_margin` vai de 6 para 16.

### 5.2 Tipografia

| Token | Valor | Peso | Uso |
| --- | --- | --- | --- |
| `TEXT_LABEL` (hoje `TEXT_SMALL`) | 11 | 600, versal, espaço 0,04 em | só rótulo de seção da lateral |
| `TEXT_CAPTION` | 12 | 400 | apoio, cabeçalho de tabela, barra de status, mono |
| `TEXT_BODY` | 13 | 400; 600 em nome e título de linha | texto e controles |
| `TEXT_EMPHASIS` | 14 | 600 | nome da sessão, título de janela |
| `TEXT_SECTION` | 16 | 600 | título de tela |

Saem `TEXT_TITLE` (15), `TEXT_HEADING` (18) e `TextStyle::Small` de 9 pt. `TEXT_OVERLAY` (20) fica para texto sobre a tela remota. Três pesos: 400, 500 em botão, 600. Mono sempre 12, exceto o terminal (13, configurável). Fontes: `Inter-Regular`, `Inter-Medium`, `Inter-SemiBold` e `JetBrainsMono-Regular` por `FontDefinitions`. O peso no binário não foi medido.

### 5.3 Forma

| Token | Valor | Uso |
| --- | --- | --- |
| `RADIUS_S` | 2 | quadrado de cor do grupo |
| `RADIUS_M` | 4 | botão, campo, peça, menu de item, aviso |
| `RADIUS_L` | 6 | janela e menu (já é o valor de `window_corner_radius`) |
| `STROKE_THIN` | 1 | divisória, contorno |
| `STROKE_FOCUS` | 2 | anel de foco e peça selecionada |
| `CONTROL_HEIGHT` | 28 | botão e campo no app |
| `CONTROL_HEIGHT_SMALL` | 24 | botão nas barras de coluna |
| `ROW_HEIGHT` | 28 | linha da lista e da lateral (hoje `CATALOG_ROW_HEIGHT` 52) |
| `TREE_ROW_HEIGHT` | 24 | árvore do SFTP (hoje 18, abaixo do alvo mínimo de 24) |
| `BAR_HEIGHT` | 32 | barra de coluna; 36 abas; 40 cabeçalho da sessão; 44 barra do catálogo |
| `COLUMN_MINIMIZED` | 28 | faixa de coluna minimizada (hoje 34) |
| `COLUMN_SIDE` / `COLUMN_TERMINAL` | 280 / 420 | SFTP e SSH (hoje 330 e 420) |
| `FOLDERS_PANEL` | 232 | lateral (hoje 220) |
| `TILE_MIN_WIDTH` | 208 | peça da grade (hoje 260); vão `SPACE_3` |
| `DIALOG_S` / `DIALOG_M` / `SETTINGS_WIDTH` | 420 / 480 / 760 | três larguras de janela; saem `DIALOG_L` e `DIALOG_XL` |

Sem sombra: janela e menu se separam do fundo por `border_strong` e pelo véu `OVERLAY_SCRIM`.

### 5.4 Cor

`AppTheme` hoje tem `background`, `surface`, `text` e `accent`; o resto vem do `egui`. Os temas embutidos atuais têm problemas medidos: texto `#8c8c8c` sobre `#1b1b1b` com 5,12:1, acento `#90d1ff` sobre `#f8f8f8` com 1,55:1 (claro) e `#005c80` sobre `#1b1b1b` com 2,33:1 (escuro). Proposta: `AppTheme` passa a ter os campos abaixo e `visuals()` preenche o `egui` a partir deles. O teste `builtin_dark_and_light_keep_egui_colors` deixa de valer e é trocado por um teste de contraste mínimo por par.

| Campo de `AppTheme` | Escuro | Claro | Nord | Vai para |
| --- | --- | --- | --- | --- |
| `background` | `#131717` | `#ffffff` | `#2e3440` | `panel_fill` da área central |
| `panel` | `#191d1d` | `#f2f6f6` | `#292e39` | lateral, barras, status |
| `surface` | `#232727` | `#ffffff` | `#3b4252` | `window_fill`, menus, peça |
| `raised` | `#2b3030` | `#e7ecec` | `#434c5e` | `widgets.inactive.weak_bg_fill` |
| `hover` | `#333939` | `#dce2e2` | `#485267` | `widgets.hovered.weak_bg_fill` |
| `border` | `#373b3b` | `#d3d9d9` | `#4c566a` | `widgets.noninteractive.bg_stroke` |
| `border_strong` | `#6c7171` | `#7c8181` | `#8691a8` | `widgets.inactive.bg_stroke`, contorno de janela |
| `text` | `#d3d9d9` | `#373b3b` | `#d8dee9` | `widgets.noninteractive.fg_stroke` |
| `text_strong` | `#f2f8f8` | `#131717` | `#eceff4` | `widgets.active.fg_stroke`, títulos |
| `text_weak` | `#a6acac` | `#5c6161` | `#c0c8d5` | `weak_text_color` |
| `accent` | `#52aaab` | `#007071` | `#88c0d0` | `selection.stroke`, foco, `hyperlink_color` |
| `accent_fill` | `#88c8c9` | `#007071` | `#88c0d0` | fundo do botão principal |
| `on_accent` | `#131717` | `#ffffff` | `#2e3440` | rótulo do botão principal |
| `selection` | `#213738` | `#dbebeb` | `#3c4a57` | `selection.bg_fill`, linha selecionada |
| `ok` | `#61b475` | `#017b37` | `#a3be8c` | ponto e texto de estado |
| `warn` | `#deb775` | `#855e00` | `#ebcb8b` | `warn_fg_color` |
| `danger` | `#e98b80` | `#a73e37` | `#f4adb3` | `error_fg_color` |
| `info` | `#55a6e6` | `#006baa` | `#81a1c1` | informação |
| `warn_bg` / `danger_bg` | `#2f2d24` / `#312726` | `#eee8db` / `#f3e4e3` | `#48494a` / `#49444f` | faixa de queda, linha que falhou |

Contraste medido dos pares que a interface usa (mínimo 4,5 para texto, 3 para limite):

| Par | Mín. | Escuro | Claro | Nord |
| --- | --- | --- | --- | --- |
| `text` / `background` | 4,5 | 12,64 | 11,34 | 9,25 |
| `text` / `selection` | 4,5 | 8,81 | 9,23 | 6,73 |
| `text_weak` / `background` | 4,5 | 7,84 | 6,29 | 7,41 |
| `text_weak` / `panel` | 4,5 | 7,38 | 5,78 | 8,07 |
| `text_weak` / `raised` | 4,5 | 5,81 | 5,28 | 5,12 |
| `text_weak` / `hover` | 4,5 | 5,11 | 4,80 | 4,65 |
| `text_weak` / `selection` | 4,5 | 5,47 | 5,12 | 5,40 |
| `on_accent` / `accent_fill` | 4,5 | 9,59 | 5,91 | 6,24 |
| `accent` / `background` | 3 | 6,62 | 5,91 | 6,24 |
| `accent` / `selection` | 3 | 4,61 | 4,81 | 4,55 |
| `border_strong` / `background` | 3 | 3,65 | 3,95 | 3,94 |
| `border_strong` / `surface` | 3 | 3,05 | 3,95 | 3,18 |
| `ok` / `panel` | 4,5 | 6,72 | 4,96 | 6,67 |
| `warn` / `surface` | 4,5 | 8,01 | 5,84 | 6,44 |
| `danger` / `raised` | 4,5 | 5,40 | 5,20 | 4,71 |
| `danger` / fundo do terminal | 4,5 | 7,65 | 6,03 | 7,97 |
| `text_strong` / `danger_bg` | 4,5 | 13,50 | 14,64 | 8,07 |

Os pares desta tabela passam nos três temas. A medição sobre o que o mockup principal desenha está na seção 9.

Cores fixas em `style.rs`, iguais nos três temas, usadas só no quadrado de 10 px do grupo (3:1 ou mais contra `background` e `panel`): índigo `#6d7cff`, ciano `#1295ab`, esmeralda `#22a06b`, âmbar `#b27d14`, rosa `#e0607a`, violeta `#9a78ea`. Menor valor medido: 3,06 (esmeralda no painel claro).

Terminal: os temas de `TerminalTheme` ficam. O `shellview-light` precisa de ajuste, porque sobre `#fafafa` o verde `#50a14f` dá 3,07, o amarelo `#c18401` 3,06, o vermelho `#e45649` 3,51 e o branco `#a0a1a7` 2,47. Proposta sobre `#fbfcfc`: vermelho `#c93c32` (4,89), verde `#2f7d32` (4,98), amarelo `#8a6100` (5,39), azul `#2f5fd0` (5,57), magenta `#9a2a98` (6,47), ciano `#0b7285` (5,43), branco `#6b6f76` (4,91).

### 5.5 Ícones

- Traço de 1,5 em caixa de 24, desenhado em 16 px (14 na árvore do SFTP). No `egui`, um módulo `icons` com `Shape::line` e `Shape::Path` em coordenadas de 24, sem fonte de ícones.
- Um significado por ícone (G9). Ícone sozinho só em ação universal: fechar, mais, minimizar, atualizar, subir nível, buscar. O resto leva rótulo.
- Estado não usa ícone colorido sozinho: ponto de 8 px mais palavra.
- Serviços: o desenho das três barras (12 de altura, larguras 3, 9 e 6).

### 5.6 Estados dos componentes

| Componente | Normal | Cursor em cima | Pressionado ou ligado | Foco | Desligado |
| --- | --- | --- | --- | --- | --- |
| Botão | `raised`, contorno `border`, texto `text_strong` | `hover` | ligado: `selection` com contorno `accent` | anel de 2 px `accent` | sem fundo, contorno tracejado, texto `text_weak` |
| Botão principal | `accent_fill`, texto `on_accent`, peso 600 | um passo mais escuro da rampa | idem | anel | como botão desligado |
| Botão discreto | sem fundo, texto `text` | `hover`, texto `text_strong` | `selection` | anel | texto `text_weak` |
| Campo | `background`, contorno `border_strong` | igual | contorno `accent` de 2 px ao editar | o mesmo contorno | contorno `border`, texto `text_weak` |
| Campo com erro | contorno `danger`, mensagem abaixo em `danger` | | | anel | |
| Linha, peça | sem fundo (peça: `surface`, contorno `border`) | `hover` (peça: contorno `border_strong`) | selecionada: `selection` (peça: contorno `accent` de 2 px) | anel | |
| Aba | texto `text_weak` | `hover` | ativa: `background`, traço superior de 2 px `accent`, peso 600 | anel | |
| Item da lateral | texto `text` | `hover` | atual: `selection`, peso 600 | anel | |

O estado desligado não usa opacidade, que derruba o contraste sem controle: usa `text_weak` e contorno tracejado. A lateral selecionada não usa faixa colorida à esquerda.

### 5.7 Densidade

Um nível só, o compacto: linha de 28, árvore de 24, barra de 32. A preferência "Tamanho da interface" (90 a 125%) já resolve quem precisa de mais área, via `pixels_per_point`. Não criar modo "confortável": dobra o teste de cada tela.

## 6. Redesign

### 6.1 Vale fazer?

Vale como reestilo com reorganização da sessão. A arquitetura de informação do mockup atual fica.

Motivos: os achados G1 a G7 pedem trocar todos os tokens de cor, tipo e forma de qualquer modo; S1 e S2 pedem mexer na estrutura da sessão; e o `theme.rs` atual tem quatro cores por tema, então a implementação em `egui` parte quase do zero nessa camada. Fazer as três coisas de uma vez custa menos que três rodadas.

### 6.2 O que muda

| Área | Atual | Proposta |
| --- | --- | --- |
| Marca | quadrado índigo com prompt | três barras e nome desenhado |
| Cor | acento índigo, três cores de serviço | neutro, um acento, serviço sem cor |
| Barra do catálogo | busca, conexão rápida, dois botões principais, título em outra linha | um campo que busca e conecta, Grade e Lista, um botão principal |
| Grade | três alturas de peça, selos sobre a imagem | altura única, estado no rodapé da peça |
| Lista | 9 colunas com caixa de seleção e selos coloridos | 7 colunas, coluna Estado, serviços em mono |
| Sessão | 158 px de barras, lateral aberta | 108 px, lateral fechada, uma barra por coluna |
| Falha ao conectar | não existe | tela com passos, causa e três saídas |
| Editor | uma coluna com rolagem | seções à esquerda, sem rolagem, guarda de alteração |
| Configurações | 7 seções, "Dados" sobrecarregada | 7 seções com "Equipe" separada e "Catálogo" no lugar de "Grade" |
| Foco | padrão do navegador | anel de 2 px, Tab preso na janela, foco devolvido |

### 6.3 Comparação medida (1440×900, Estação 301, três colunas)

| Medida | Auditado (`95d559b`) | Mockup principal unificado |
| --- | --- | --- |
| Altura até o conteúdo da coluna VNC | 158 px | 108 px |
| Área útil da coluna VNC | 442×715 | 738×768 |
| Tela remota de 800×600 em "Ajustar" | 426×320 (53%) | 738×554 (92%) |
| Largura do terminal | 440 px | 420 px |
| Tamanhos de fonte na sessão | 5 | 4 |
| Alturas de controle | 8 | 2, mais a linha de 28 |
| Combinações abaixo de 4,5:1 no tema claro (grade, lista e sessão) | 47 | 0 |

As medidas do auditado saem de `atual-05-sessao-escuro.png`; as do mockup unificado, do DOM em Chrome headless (`novo-sessao-escuro.png`).

### 6.4 Cobertura

O redesign parcial foi unificado no mockup principal e apagado. Os fluxos que ele não cobria receberam os tokens e os componentes da seção 5 sem perder comportamento: mural, janela destacada, executar em várias (quatro passos), importação do `~/.ssh/config`, catálogos da equipe, encaminhamento de portas, verificação de estado por grupo, menus de contexto, arrastar e soltar, renomear no lugar, seleção em lote, tela cheia do VNC, comandos salvos, fila, permissões e download do SFTP, busca do terminal, folha de atalhos e configurações.

### 6.5 Restrições do egui conferidas no desenho

- Sem sombra, blur ou gradiente; o véu da janela é uma cor com alfa (`OVERLAY_SCRIM`).
- Nada animado além da barra de progresso e do ponto de espera.
- Texto vertical na faixa minimizada: o `egui` não gira texto direto. Alternativas: `TextShape` com `angle`, ou as três letras empilhadas. Decisão a tomar na implementação.
- Contorno tracejado do botão desligado: `Shape::dashed_line`. Se custar, usar contorno `border` contínuo.
- O anel de foco afastado 1 px precisa de `expand` no `Rect` do widget; dentro de áreas com recorte ele pode ser cortado, então listas e barras reservam 2 px de margem.

## 7. As 10 mudanças de maior impacto, em ordem

1. **Tela de falha de conexão** (S8). É o caso mais comum no suporte e hoje não tem desenho.
2. **Guarda de alteração no editor e foco em "Cancelar" na chave de host** (E1, D1). Um evita perda de trabalho, o outro evita aceitar chave sem ler.
3. **Tokens de cor novos nos três temas** (G1, G2, G4, G5). Zera as falhas de contraste e destrava o tema claro.
4. **Foco visível e todo controle alcançável por teclado** (A1, A2, A3, D2).
5. **Sessão com uma barra por coluna e lateral fechada** (S1, S2). Triplica a área da tela remota.
6. **Serviço sem cor e acento próprio** (G3, C5). Uma cor passa a ter um significado.
7. **Escala tipográfica de quatro passos, base 13** (G6). Tira a maior parte do texto de 10 e 11 px.
8. **Grade com peça de altura única e estado fora da imagem** (C1, C2, C4).
9. **Um campo para buscar e conectar, um botão principal por tela** (C6).
10. **Erro e estado sempre com texto no lugar onde aconteceram** (G10, G11, S4, A5, E5).

Em seguida, por ordem: editor em seções (E2), marca aplicada (seção 4), limpeza de rótulos e ícones (G8, G9, G12), configurações (K1 a K4).

## 8. O que não mudar

- A sessão em três colunas na ordem SFTP, VNC, SSH, com faixa minimizada e divisor arrastável. É o conceito do produto e virou o símbolo.
- A aba "Catálogo" fixa à esquerda das abas de sessão e `Ctrl+1` a `Ctrl+9`.
- A Grade com a última imagem guardada, sem abrir conexão, e a alternância com a Lista sem mover a barra.
- "Verificar estado" por grupo, explícito, com a idade do resultado. Nenhum tráfego em segundo plano.
- A lateral de grupos com contagem, cor de grupo e arrastar para mover.
- O fluxo de quatro passos de "executar em várias", com revisão e aviso de comando perigoso.
- A faixa de conexão perdida que mantém o histórico do terminal e conta as tentativas.
- A credencial herdada do grupo e o texto que explica de onde ela vem.
- `Ctrl+Z` para mover e excluir, com "Desfazer" no aviso.
- Seleção de texto só no que se copia (host, caminho, terminal, impressão digital).
- O tom dos textos: frases curtas, em pt-BR, dizendo a consequência ("Se o salto cair, esta sessão cai junto").
- A regra do cabeçalho do mockup: cor só por token, sem blur, sem gradiente, medidas em pontos.
- Os temas de terminal Solarized e Gruvbox como estão.

## 9. Aplicação no mockup principal

Verificação de 29/11/2026 sobre `docs/mockup/shellview.html`, em Chrome headless 1440×900 dirigido por CDP.

| Medida | Auditado (`95d559b`) | Unificado |
| --- | --- | --- |
| Altura até o conteúdo da coluna VNC | 158 px | 108 px |
| Tela de 800×600 com a lateral fechada | 426×320 | 738×554 |
| Falhas de contraste em Grade, Lista, sessão e queda, escuro | 59 | 0 |
| Idem, claro | 315 | 0 |
| Idem, Nord | 117 | 0 |
| Falhas de contraste em 27 telas e janelas por tema (três temas) | não medido | 0 |

- Contraste: texto a 4,5:1 (3:1 se grande); ícone, contorno de campo e de controle agrupado, barra do símbolo de serviço e ponto de estado a 3:1. Cor calculada contra o fundo efetivo, com opacidade. A tela remota simulada fica de fora. As 27 telas incluem catálogo, lote, conexão rápida, catálogo vazio, sessão, queda, falha, menus, editor com erro, configurações, executar em várias, chave de host, portas, permissões, importação, atalhos, mural, janela destacada e avisos.
- Teclado: do topo da página, Tab até a busca, seta até a peça, Enter abre a janela de chave de host com foco em Cancelar, Tab fica preso nela, Enter em "Confiar e conectar" abre a sessão com o foco na aba; F6 passa por árvore do SFTP, tela VNC e terminal; o comando digitado roda; `Ctrl+,` abre as configurações e Esc devolve o foco ao terminal; `Ctrl+N`, uma letra e Esc mostram "Há alterações não salvas" com Descartar em foco.
- Console sem erro em todos os percursos.

Decisões tomadas na unificação, para o dono conferir:

- A linha "Conectar a …" aparece quando o texto tem `@`, `:` ou `.` e o host não está no catálogo, ou quando um nome solto não casa com nenhuma conexão. Um nome que casa com o catálogo mostra só as conexões.
- Na Grade o salto aparece como ícone com dica e nome acessível; o texto "via" fica na Lista e no cabeçalho da sessão.
- No catálogo `Ctrl+B` recolhe a lateral num trilho de ícones; na sessão mostra ou esconde a lateral inteira.
- `atual-*` ficaram como registro do mockup auditado; `novo-*` foram refeitas a partir do mockup unificado.

### 9.1 Correções da avaliação de uso (29/11/2026)

Os 29 pontos da avaliação de uso foram reproduzidos no mockup anterior e conferidos depois, em Chrome headless dirigido por CDP a 1440×900 e 1024×700, com clique, arrasto e teclado reais.

| Medida | Resultado |
| --- | --- |
| Falhas de contraste em 31 telas e estados por tema, 1440×900 (três temas) | 0 |
| Idem, 1024×700 | 0 |
| Largura mínima sem corte | 1024 px (era 1100) |
| Console | sem erro |

As 31 telas incluem Grade com peças sem tela, Lista ordenada, legenda de serviços, lote e o menu dele, sessão com números de aba, faixas de captura e de só ver, SFTP com quatro colunas e seleção múltipla, sessão desconectada e que não conectou, editor com teste, pedido de credencial com senha recusada, chave de host que mudou, executar em várias, mural com máquina fora do ar, arrasto proibido e avisos.

Decisões tomadas nesta rodada, para o dono conferir:

- Esc no catálogo limpa primeiro a seleção múltipla e depois a busca.
- Na sessão que não conectou ou parou de tentar, o cabeçalho mostra "Fechar a aba"; tentar de novo fica na tela de falha e na faixa de queda, que já têm o botão.
- Marcas de estado: ponto cheio (conectada), ponto que pulsa (conectando ou reconectando), anel vazado (desconectada), triângulo de alerta (não conectou).
- O número de `Ctrl+1` a `Ctrl+9` aparece só com Ctrl pressionado, depois de 300 ms.
- Na coluna SSH, "Comandos" e "Em várias…" nunca vão para o "…"; sem largura ficam só com o ícone. Log e Buscar vão para o "…".
- Baixar usa a pasta padrão; "Baixar para…" no menu do arquivo e a configuração "Perguntar sempre" perguntam.
- Senha vazia não entra em conexão SSH por senha, nem na rápida; a senha do VNC na rápida pode ficar vazia.
- Chave de host que mudou: só sai do bloqueio removendo a chave antiga, com o host digitado, e conferindo a nova.
- No mockup, a senha "errada" simula a recusa do servidor; a dica aparece nas janelas de senha.

### 9.2 Quinta rodada: correções, importação, estado automático, sessão responsiva e configurações (29/11/2026)

Verificação em Chrome headless dirigido por CDP, com clique, arrasto e teclado reais, a 1440, 1280, 1100, 1024 e 800 px de largura, alturas 900 e 700. Cada bug da avaliação de uso foi reproduzido no mockup anterior antes da correção; o do "Baixar ~/Downloads" pedindo pasta só aparece com "Perguntar sempre" ligado, e o rótulo passou a dizer o que o item faz.

| Medida | Resultado |
| --- | --- |
| Falhas de contraste em 45 telas e estados por tema, 1440×900, 1024×700 e 800×700 | 0 em Escuro, Claro, Nord e Dracula; 0 em Alto contraste com a meta AAA (texto 7:1, ícone e contorno 4,5:1) |
| Pares de cor medidos por rodada de 225 telas | cerca de 66 mil |
| Largura mínima da janela | 720 px (era 1024) |
| Console | sem erro, no headless e no navegador embutido |

Larguras mínimas úteis das colunas, que decidem quando a sessão empilha:

| Coluna | Mínimo | Por quê |
| --- | --- | --- |
| VNC | 480 px | tela remota de 800×600 em escala 0,6; abaixo disso o texto de 13 px da tela remota cai para menos de 8 px |
| SFTP | 260 px | nome com 150 px e a coluna Tamanho; caminho de `/home/ops/logs` sem corte |
| SSH | 320 px | cerca de 38 colunas de terminal: prompt e um comando curto numa linha, duas abas de 88 px na barra |

Modo da sessão medido (largura da janela, lateral; colunas em px):

| Janela | Lateral | 3 colunas | 2 colunas (VNC e SSH) |
| --- | --- | --- | --- |
| 1440 | fechada | lado a lado: SFTP 280, VNC 738, SSH 420 | lado a lado: VNC 991, SSH 420 |
| 1440 | aberta | lado a lado: SFTP 280, VNC 506, SSH 420 | lado a lado: VNC 759, SSH 420 |
| 1280 | fechada | lado a lado: SFTP 280, VNC 578, SSH 420 | lado a lado: VNC 831, SSH 420 |
| 1280 | aberta | empilhado, 1048 de largura | lado a lado: VNC 599, SSH 420 |
| 1100 | fechada | lado a lado: SFTP 280, VNC 480, SSH 338 | lado a lado: VNC 651, SSH 420 |
| 1100 | aberta | empilhado, 868 | empilhado, 868 |
| 1024 | fechada | empilhado, 1024 | lado a lado: VNC 575, SSH 420 |
| 1024 | aberta | empilhado, 792 | empilhado, 792 |
| 800 | fechada ou aberta | empilhado, 800 ou 568 | empilhado, 800 ou 568 |

Empilhado, o SFTP fica com 340 px de altura, a tela VNC na proporção 4:3 limitada à área visível e o SSH com 320 px, que cresce se sobrar espaço; divisórias horizontais mudam SFTP e SSH, com mouse e com as setas. A folga de 48 px foi conferida redimensionando: 1100 lado a lado, 1050 empilha, 1080 continua empilhado, 1110 volta. F6 passa por SFTP, VNC e SSH nos dois modos.

Decisões tomadas nesta rodada, para o dono conferir:

- Avisos moram na barra de status, um por vez, com faixa lateral na cor do tipo; info some em 3 s, com ação em 6 s, erro fica. Na tela cheia aparecem centrados no topo. O fim de um download não avisa se a fila de transferências está à vista.
- Captura total e Só ver viraram etiqueta na barra da coluna VNC, para a imagem não perder altura.
- Abas de terminal encolhem até 88 px ("1 bash" inteiro); as que não cabem vão para um botão "+N".
- Ligar uma coluna do SFTP que não cabe mostra "Alargar para N px" na própria coluna, sem aviso flutuante.
- O menu do arquivo sempre tem "Baixar em <pasta>" (direto) e "Baixar para…" (pergunta); "Perguntar sempre" vale para o duplo clique e para Baixar da seleção.
- Na Grade, o estado ocupa a linha do host e a data da imagem guardada ganhou linha própria.
- Estado das máquinas: o filtro usa o resultado da última verificação; durante a verificação só o ponto de cada conexão muda, e filtro, ordem e contagens se refazem no fim, para o foco não pular.
- Importação: SSH e VNC do mesmo host viram uma conexão; pasta da origem com o nome de um grupo existente cai nele (Remmina "Filial 117" vai para Filiais / Filial 117).
- Alto contraste e Dracula trazem cores de grupo próprias. No Dracula, texto fraco, contorno forte e vermelho foram clareados (`#c6cbe6`, `#9a9fc6`, `#ffb0b0`) para passar 4,5:1 e 3:1 nas superfícies; o restante é a paleta oficial.
- A licença Apache-2.0 aparece no Sobre com o cabeçalho e a nota de que o texto completo vem embutido no app; a MIT aparece inteira.
- O seletor de cor usa gradiente na área de saturação e na faixa de matiz; no app é o `color_picker` do egui, desenhado com malha.

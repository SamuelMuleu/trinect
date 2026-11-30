# Roadmap da v0.1

Todo o escopo de [VISAO.md](VISAO.md) entra na v0.1. As fases abaixo são marcos internos; cada uma termina com teste automatizado e verificação manual registrada.

| Fase | Entrega | Verificação |
|------|---------|-------------|
| 0 | Workspace, cliente RFB mínimo (3.3/3.7/3.8, None, VNC auth, Raw, CopyRect, DesktopSize), janela `egui` mostrando a tela, mouse e teclado | Testes com servidor RFB falso; conexão a TigerVNC em Docker |
| 1 | Codificações Hextile, ZRLE, Tight (JPEG), Cursor, ExtendedDesktopSize; VeNCrypt X509 (subtipos TLS anônimos fora, ver VISAO.md); área de transferência; escala e 1:1; reconexão automática; captura de teclado com F8 | Testes por codificação com dados de referência; medição de latência e memória |
| 2 | SSH com `russh`: senha, chave, agent, `known_hosts` próprio; túnel local para o VNC | Teste contra `sshd` em Docker |
| 3 | Terminal com `alacritty_terminal`: abas, busca, links, log, fonte e histórico | Rodar `vim`, `htop` e `less` sem quebra de tela |
| 4 | SFTP: árvore, fila, retomada, arrastar, `chmod`/`chown`; integrações entre colunas | Transferir 1 GB com queda de rede no meio |
| 5 | Catálogo TOML com pastas, tags, busca, export/import; cofre do sistema; formulário de conexão com escolha de serviços; layout de três colunas minimizáveis; tela de configurações | Teste de ida e volta do TOML; cofre no Linux e no Windows |
| 6 | Grade de miniaturas com taxa e qualidade ajustáveis; seletor de monitor | 20 sessões abertas com consumo medido |
| 7 | Temas personalizáveis; tradução pt-BR e inglês (Fluent) | Troca de idioma e tema sem reiniciar |
| 8 | CI, AppImage, `.deb`, instalador Windows, atualização automática assinada | Instalar e atualizar em Debian e Windows 11 limpos |

## Ordem de execução

O catálogo, o cofre, o formulário de conexão, as colunas minimizáveis e a tela de configurações da fase 5 foram feitos antes das fases 3 e 4, em 22/11/2026, para o app abrir na lista de conexões em vez do formulário de endereço. A coluna SFTP aparece quando marcada na conexão e fica vazia até a fase 4. Da fase 5 falta verificar o cofre no Windows (Credential Manager).

A fase 3 ficou pronta em 22/11/2026. Fora dela: relatório de mouse ao programa remoto (cliques e roda em `htop` ou `vim` com `mouse=a`; a roda já rola o `less` e o `vim` sem ele), itálico e ligaduras de fonte.

A fase 4 ficou pronta em 22/11/2026: 1 GB baixado e enviado de volta contra o `sshd` em Docker com `docker pause` de 8 s no meio, retomado de mais de 340 MB e com o sha256 conferido nos dois sentidos. Fora dela, por limite do `winit`: arrastar da árvore para o gerenciador de arquivos, e soltar arquivos do gerenciador numa sessão Wayland.

A fase 6 ficou pronta em 22/11/2026. A taxa das miniaturas é imposta ao servidor: o cliente só pede a próxima atualização depois do intervalo (`Config::update_interval`), e as sondas de 1 pixel do vigia de conexão não aumentam a taxa. A qualidade combina JPEG e compressão Tight com redução no cliente antes da textura.

Medição de 20 sessões na grade, em 22/11/2026: build release, Xvfb 1600x1000 com renderização por software (llvmpipe), 20 Xvnc 1024x768 do TigerVNC num container Docker, cada um com `top -d 1` num xterm. Média de 60 s depois de 15 s de aquecimento; o tráfego é o enviado pelo container.

| Taxa e qualidade | RSS | CPU (um núcleo) | Tráfego |
|------------------|-----|-----------------|---------|
| Catálogo, sem grade | 169 MB | 0% | 0 |
| 1 quadro a cada 5 s, mínima | 249 MB | 18% | 23 KB/s |
| 1 quadro/s, baixa (padrão) | 272 MB | 24% | 100 KB/s |
| 5 quadros/s, alta | 390 MB (pico 415) | 77% | 108 KB/s |

No padrão, a CPU se divide em cerca de 9% do llvmpipe, 8% da thread da interface (redução das imagens) e 4% das threads do Tokio (decodificação); com GPU a parte do llvmpipe sai do processo. Ao voltar ao catálogo as 20 conexões fecham: 0 sockets, 0 bytes do servidor e 0% de CPU em 20 s; o RSS não volta ao valor inicial porque o alocador guarda a memória liberada.

O seletor de monitor foi verificado num Xvnc 3200x900 com dois monitores de 1600x900 criados por SetDesktopSize: o monitor 2 aparece recortado e ampliado, e um clique em (500, 600) da janela chegou ao servidor em (2100, 524), dentro dele. A grade pelo túnel foi verificada com o `sshd` em Docker, cujo x11vnc só escuta em `localhost`.


A fase 7 ficou pronta em 22/11/2026. Temas do app (claro, escuro, Nord) e do terminal (ShellView escuro e claro, Solarized Dark, Gruvbox Dark); uma cópia de qualquer um é renomeada e recolorida nas configurações e fica em `preferences.toml` como cores `#rrggbb`. Espaçamentos, raios, tamanhos de texto e cores fixas ficam em `style.rs`; as cores de tema em `theme.rs`. O texto da interface vem de `locales/{pt-BR,en}/*.ftl`, embutidos no binário; o idioma inicial segue o locale do sistema. Um teste confere que os dois idiomas têm as mesmas chaves e variáveis, que toda chave usada no código existe e que não sobra texto visível fora do Fluent (literal com acento, com duas palavras ou passado direto a um widget). Verificação: com a sessão de três colunas aberta contra o `shellview-sshd` em Docker, a janela de configurações sobre a sessão trocou o tema, o tema do terminal, uma cor de uma cópia editável e o idioma, sem reconectar; o terminal manteve o histórico. Fora dela: as mensagens de erro de `shellview-rfb` e `shellview-ssh` continuam em pt-BR nos dois idiomas, e `human_size` usa vírgula decimal também em inglês.

## Redesenho: do mockup ao app

A interface de referência é `docs/mockup/shellview.html`, com a marca da direção A (`docs/marca/`) e o sistema de design de `docs/ux/avaliacao-ux-ui.md` (seções 5, 9.1 e 9.2). A v0.1 sai com o app igual ao mockup e tudo funcional: as fases R portam a interface das funções que já existem e as fases F trazem as que o mockup desenhou e o app não tem; a fase 8 (distribuição) fica por último, depois de todas.

Critério de pronto de cada fase: as telas e estados que ela cobre, capturados no app e no mockup no mesmo tamanho de janela e tema, têm a mesma disposição, as mesmas medidas da seção 5, as mesmas cores por token, os mesmos textos e o mesmo comportamento de mouse e teclado. A renderização de fonte do `egui` difere da do navegador; diferença de pixel que não muda medida, cor ou texto não conta.

Decisões do redesenho (29/11/2026):

- A grade ao vivo da fase 6 sai do catálogo; o código das miniaturas passa ao mural (F4), que abre várias telas ao vivo só quando o usuário escolhe.
- Ctrl direito libera o teclado por padrão; `release_key = "F8"` salvo migra para ele. Se uma plataforma não entregar `Key::ControlRight`, isso fica registrado na fase R4.
- Inter (Regular, Medium, SemiBold) e JetBrains Mono embutidas no binário (OFL), com o aumento de tamanho medido na R0.
- O catálogo da equipe vindo de repositório chama o `git` instalado, que já tem a autenticação do usuário, em vez de uma biblioteca git.

| Fase | Entrega | Testes | Verificação manual |
|------|---------|--------|--------------------|
| R0 | Tokens de `style.rs` (seções 5.1 a 5.3); `AppTheme` com os 19 campos da seção 5.4 e `visuals()` derivado deles; temas Escuro, Claro, Nord, Alto contraste e Dracula; `shellview-light` do terminal corrigido; Inter e JetBrains Mono embutidas; módulo `icons` (traço 1,5 em caixa de 24); componentes da seção 5.6 (botão principal, discreto, campo, aba, item da lateral, anel de foco de 2 px, desligado sem opacidade) | Contraste mínimo por par em todo tema embutido (4,5 e 3; 7 e 4,5 no Alto contraste), no lugar de `builtin_dark_and_light_keep_egui_colors`; `preferences.toml` com tema antigo de 4 cores carrega; chaves Fluent | Telas atuais nos cinco temas, capturadas e comparadas com `novo-*.png` |
| R1 | Casca: barra de abas com Catálogo fixo e várias sessões abertas (`Ctrl+1` a `Ctrl+9`, número com Ctrl seguro por 300 ms), barra de status com um aviso por vez (info 3 s, com ação 6 s, erro fica), janela mínima de 720 px | Ciclo de vida de duas sessões (abrir, trocar, fechar, queda numa sem afetar a outra); fila de avisos | Duas sessões contra o `sshd` em Docker, troca por atalho e por clique |
| R2 | Catálogo, Lista: lateral de grupos com contagem, cor RGB e trilho com `Ctrl+B`; um campo que busca e conecta ("Conectar a …"); Lista de 7 colunas ordenáveis com coluna Estado; favoritas e recentes; seleção múltipla, menus de contexto, renomear no lugar, arrastar para grupo, excluir com `Ctrl+Z`; catálogo vazio | Ordenação, filtro por grupo, regras de soltar (nunca em si, num descendente ou sobre nome igual), desfazer, regra do "Conectar a …", TOML de ida e volta com cor de grupo e favorita | Teclado do topo: Tab, setas, Enter, Esc limpa seleção e depois busca |
| R3 | Catálogo, Grade: tela inicial, peça de altura única, última imagem guardada ao fechar a sessão VNC, "Sem tela" nas só SSH, data da imagem, Grade e Lista sem mover a barra. A grade ao vivo da fase 6 sai do catálogo; o código das miniaturas fica para o mural (F4) | Gravar e ler a imagem por conexão; colunas da grade; nenhuma conexão aberta pela grade | Abrir e fechar sessão no x11vnc em Docker, imagem na peça; `ss` sem socket com a grade aberta |
| R4 | Sessão: cabeçalho de 40, uma barra de 32 por coluna, lateral fechada, faixa minimizada de 28, empilhamento pela largura (SFTP 260, VNC 480, SSH 320, folga 48) com divisórias horizontais, F6 entre colunas, etiquetas Captura total e Só ver, abas do terminal até 88 px e "+N", faixa de queda e tela de falha com passos e causa; Ctrl direito libera o teclado, F8 salvo migra | Modo da sessão para cada linha da tabela de 9.2 e a histerese (1100, 1050, 1080, 1110); migração de `release_key`; Ctrl direito no `VncView` | Janela de 1440 a 800 contra o Docker; Ctrl direito no Xvfb com `xdotool` e no Windows |
| R5 | Editor de conexão em seções (Geral, SSH e SFTP, VNC), guarda de alteração, teste de conexão; janelas de chave de host com foco em Cancelar, chave que mudou com bloqueio, pedido de credencial; Tab preso na janela e foco devolvido | Guarda de alteração; validação por campo; regra de remover a chave antiga | `Ctrl+N`, uma letra e Esc mostram "Há alterações não salvas"; chave trocada no `sshd` do Docker |
| R6 | Configurações nas seções do mockup (Aparência, Catálogo, Sessão, Terminal, Teclado, Equipe, Atualizações, Privacidade, Diagnóstico, Sobre); atalhos editáveis com conflito e tecla reservada; editor de tema com contraste ao vivo, exportar e importar TOML; restaurar layout e configurações | Conflito de atalho; tema personalizado de ida e volta e reprovado por contraste; textos Fluent nos dois idiomas | Troca de tema e idioma com sessão aberta, sem reconectar |
| F1 | Importar `~/.ssh/config`, Remmina, mRemoteNG, PuTTY, MobaXterm e CSV com prévia, duplicata por host e porta e desfazer; cadastro em lote por faixa de IPs | Um arquivo de exemplo por formato | Importar arquivos reais de cada programa |
| F2 | Estado automático: teste de porta TCP ao abrir e a cada 5 min, até 8 ao mesmo tempo, "Verificar tudo" e por grupo | Agendador e limite de paralelismo com servidor falso | Medir conexões abertas com `ss` durante uma rodada |
| F3 | Salto SSH (ProxyJump) e encaminhamento de portas | Contra dois `sshd` em Docker | VNC e SFTP pelo salto |
| F4 | Mural com várias telas ao vivo sob demanda, com taxa e qualidade escolhidas ao abrir (reaproveita as miniaturas da fase 6), e sessão em outra janela | Taxa imposta ao servidor, como na fase 6 | 20 telas medidas como na fase 6 |
| F5 | Comandos salvos e executar em várias máquinas em quatro passos, com revisão e aviso de comando perigoso | Detecção de comando perigoso; resultado por máquina | Três `sshd` em Docker, uma fora do ar |
| F6 | Catálogo compartilhado da equipe: arquivo TOML numa pasta ou num repositório git, sincronizado só quando o usuário pede, somente leitura ou editável, sem senhas | Mescla, proteção de grupos somente leitura, recusa de soltar neles | Pasta compartilhada e repositório git local |

A fase R0 ficou pronta em 30/11/2026 (`cda823c`, `058a830`, `5685c96`, `4e97309`, `bb437df`):

- Módulo `icons` com os 59 ícones de `ICONS` do mockup, guardados como os elementos SVG na caixa de 24 (caminho, círculo, retângulo, polígono) e achatados ao desenhar, com pontas redondas; teste de que todo ícone fica dentro da caixa e de leitura dos caminhos.
- Módulo `components`: botão normal, principal (`accent_fill`, `on_accent`, peso 600, contorno `text_strong` sob o cursor como no mockup), discreto, de ícone, ligado (`selection` com contorno `accent`), campo e campo com erro, aba, item da lateral, janela modal com o véu `scrim`. Anel de foco de 2 px afastado 1 px; no Alto contraste, 3 px afastado 2 px, como o mockup. Desligado sem opacidade: contorno tracejado `border_strong` e texto `text_weak`. Alto contraste contorna abas e itens da lateral com `border`, e o atual com 2 px de `accent`.
- Telas atuais com os componentes onde a troca era direta: ações das janelas, barras do catálogo, das configurações, da grade e da sessão, campos de formulário, pastas da lateral, abas do terminal e os botões de símbolo (×, ⟳, ↑, ▲, ▼, –, +), que passam a ícone com dica. Menus de contexto ficam com o botão do `egui`.
- Saíram de `style.rs` por não terem uso: `SPACE_6`, `ICON_SIZE_SMALL` e `ICON_SIZE_LARGE` (voltam com a árvore do SFTP na R4 e as telas vazias da R2). Entraram `CONTROL_HEIGHT_SMALL`, `ROW_HEIGHT`, `BUTTON_PADDING`, `BUTTON_GAP`, `FOCUS_OFFSET` e `FOCUS_OFFSET_STRONG`.
- Binário release do `shellview` no Linux: 43 468 848 bytes em `fa786ca` e 44 062 056 depois da R0 (+593 208, +1,4%); sem símbolos, 32 161 736 e 32 745 032 (+583 296, +1,8%). As quatro fontes somam 480 952 bytes; o resto do aumento é o código de temas, ícones e componentes.
- Verificação manual: build release em Xvfb 1440x900 com `xdotool`, catálogo, configurações e sessão VNC pelo túnel SSH contra o `shellview-sshd` em Docker, nos cinco temas, mais a conexão rápida e a chave de host. Cores, fontes, raio, botão principal, campo, item da lateral e anel do Alto contraste batem com os tokens de `novo-*.png`. A disposição ainda é a antiga, como previsto: barra do catálogo em uma linha com cinco botões, lista de 52 px com selos, barra da sessão única, fundo cinza fixo ao redor da tela remota e lateral com setas de texto; isso muda nas fases R1 a R4.

A fase R1 ficou pronta em 30/11/2026 (`fb2644b`, `cc4a7a8`, `2b2149e`):

- `tabs.rs`: `Tabs<T>` guarda as sessões abertas ao lado do Catálogo fixo; `Ctrl+1` a `Ctrl+9` mostram a sessão de mesmo número e um número além da última não faz nada; fechar mostra a aba que toma o lugar, ou a anterior, ou o Catálogo. `CtrlHold` mostra os números depois de 300 ms com Ctrl seguro. Atalhos e Ctrl não valem enquanto a tela remota segura o teclado.
- `notices.rs`: um aviso por vez na barra de status, o mais novo; info e ok somem em 3 s, com ação em 6 s, erro fica e volta quando o mais novo some. Sem aviso, a barra mostra a contagem no Catálogo e "nome: estado" na sessão. O aviso ocupa só a largura do conteúdo, com a ação logo depois do texto, como o `.toast` do mockup.
- Conectando aparece dentro da aba, com Cancelar, sem janela modal; falha ou queda fecha só aquela aba e deixa erro com "Reabrir"; fechar avisa "Sessão com X fechada." com "Reabrir". Chaves de host desconhecidas esperam em fila.
- Fechar a sessão encerra a conexão SSH: o `Proxy` do terminal guardava um remetente forte do canal de comandos da própria tarefa do shell, que não terminava e segurava o `Link` (falha anterior à R1, também no Desconectar).
- Verificação manual: build release em Xvfb 1440x900 com `xdotool`, tema escuro, duas sessões SSH contra o `shellview-sshd` em Docker. Troca por clique, `Ctrl+1` e `Ctrl+2` com o terminal focado; números com Ctrl seguro por 600 ms e ausentes com 100 ms; fechar uma aba mostra o aviso, que some em 6 s, e "Reabrir" abre a conexão numa aba nova no fim da barra, com o Catálogo ou outra sessão à mostra. `ss` mostrou 2, 1 e 0 conexões ao fechar as abas. Matar o `sshd-session` de uma sessão encerra o terminal dela e a outra segue respondendo. Janela com dica de mínimo de 720x480; em 720 px a barra de abas e a sessão cabem. Barra de abas e aviso comparados com o mockup renderizado no Chrome em 1440x900.
- Diferenças que ficam: número da aba em JetBrains Mono Regular (o peso 600 não está embutido); a sessão só SSH que perde a conexão continua com ponto verde e "conectada" na barra, com o terminal "encerrado", enquanto o mockup mostra a aba em falha; dicas à direita da barra de status, aviso centrado na tela cheia, arrastar abas, menu de contexto da aba e `Ctrl+W` (R2 e R4). Em 720 px a barra de ferramentas antiga do catálogo se sobrepõe ao título e à busca; a R2 a troca pelo campo único. `terminal-screen` usa `Id::unique` fixo, então o foco do terminal pode parecer compartilhado entre sessões (R4).

A fase R2 ficou em parte pronta em 30/11/2026 (`cbabe33` e o commit seguinte), sem a verificação manual completa:

- Feito: lateral de grupos com contagem, cor própria (`folder_colors` no TOML, ou cor do tema por nome) e trilho com `Ctrl+B`; Todas, Favoritas, Recentes (8, por `last_used`) e Sem grupo; campo único que busca (`#tag` olha só as tags) e oferece "Conectar a … sem salvar" pela regra da seção 9 da avaliação, abrindo a conexão rápida preenchida; Lista em seções por grupo com Nome, Host, Grupo (só em Recentes), Estado, Tags (a partir de 900 pt), Serviços (três barras) e Último acesso (some abaixo de 640 pt), ordenáveis; seleção por clique, `Ctrl`, `Shift`, `Ctrl+A` e espaço, barra de lote; menus de contexto da conexão, do lote e do grupo; renomear no lugar (F2 e grupo pelo menu); arrastar conexões e grupos para grupo; excluir, mover e renomear com `Ctrl+Z` e aviso com Desfazer (senhas do cofre só saem quando o passo deixa a pilha ou ao fechar o app); catálogo vazio, busca sem resultado e listas vazias com texto próprio; dicas à direita da barra de status.
- Testes: `catalog_list` (ordenação natural e por coluna, filtros, regra do "Conectar a …", regras de soltar e renomear, desfazer, cor herdada) e TOML de ida e volta e arquivo antigo sem os campos novos. `cargo test --workspace`, `clippy --all-targets` e `fmt` limpos.
- Conferido em Xvfb, tema Escuro: lista em 1440x900, lote com `Ctrl+A`, "Conectar a …", 720 px com e sem trilho, sem a sobreposição da R1.
- Falta: percurso só no teclado (Tab, setas, Enter, Esc) conferido no app, comparação lado a lado com o mockup nos cinco temas, arrastar e renomear exercitados no app. Diferenças conhecidas: Estado mostra só a sessão aberta (sem verificação de portas); "Conectar a …" de host só SSH ainda abre o formulário rápido, que pede o endereço VNC; texto cortado sem reticências nas colunas estreitas.

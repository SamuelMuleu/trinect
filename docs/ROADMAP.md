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

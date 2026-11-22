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

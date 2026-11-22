# Visão do ShellView

ShellView é um cliente de acesso remoto em Rust que junta VNC, SSH e SFTP para o mesmo host numa única janela, para Linux e Windows.

## Problema

Quem dá suporte a muitas máquinas Linux (caixas de loja, quiosques, servidores com interface gráfica) alterna entre um visualizador VNC, um terminal SSH e um cliente SFTP, digitando o mesmo endereço e a mesma credencial três vezes. O VNC trafega sem criptografia na rede local e cai sem reconectar.

## Sessão

Uma conexão do catálogo tem um host e de um a três serviços, escolhidos no cadastro: SFTP, VNC e SSH, cada um com porta e credencial próprias. A sessão abre em três colunas, cada uma minimizável:

```
┌────────────┬──────────────────────────┬────────────────┐
│ SFTP       │ VNC                      │ SSH            │
│ árvore de  │ tela remota              │ abas de        │
│ pastas     │                          │ terminal       │
└────────────┴──────────────────────────┴────────────────┘
```

SFTP, terminais e o túnel do VNC compartilham uma única conexão SSH.

## Decisões

| Tema | Decisão |
|------|---------|
| Licença | MIT OR Apache-2.0 |
| Plataformas | Linux e Windows |
| Interface | `egui`/`eframe`, binário único |
| Idioma | pt-BR por padrão, inglês como opção |
| VNC | RFB 3.3, 3.7 e 3.8; autenticação None, VNC e VeNCrypt com certificado (X509None, X509Vnc, X509Plain); codificações Raw, CopyRect, Hextile, ZRLE, Tight; pseudo-codificações DesktopSize, ExtendedDesktopSize e Cursor |
| RealVNC | Servidor RealVNC só com autenticação VNC padrão; o protocolo proprietário RA2 fica de fora |
| VeNCrypt anônimo | TLSNone, TLSVnc e TLSPlain ficam de fora: exigem Diffie-Hellman anônimo, que o `rustls` não implementa, e OpenSSL complicaria o build no Windows. Nesses servidores a criptografia vem do túnel SSH |
| Túnel | VNC pelo túnel SSH quando a conexão tem SSH; opção por conexão, ligada por padrão |
| SSH | `russh`; senha, chave (ed25519, RSA, ECDSA) e agent do sistema |
| Chave de host | Pergunta na primeira conexão; recusa se mudar |
| Terminal | `alacritty_terminal`; abas na coluna, busca no histórico, links e IPs clicáveis, log em arquivo, fonte e histórico configuráveis |
| SFTP | Fila com progresso, retomada, arrastar de e para o gerenciador de arquivos, `chmod` e `chown` |
| Integrações | SFTP segue o `cd` do terminal (OSC 7), arrastar arquivo para o terminal cola o caminho, editar arquivo remoto no editor local, área de transferência sincronizada |
| Várias máquinas | Grade de miniaturas ao vivo, ~1 quadro/s por padrão, qualidade ajustável |
| Escala | Ajustar à coluna mantendo proporção; atalho para 1:1; seletor de monitor remoto |
| Teclado | Captura total na tela VNC; tecla de escape configurável (F8) |
| Catálogo | Pastas, tags e busca; arquivo TOML sem segredos; exportar e importar |
| Credenciais | Cofre do sistema: Secret Service no Linux, Credential Manager no Windows |
| Status | Só ao abrir a conexão; nenhum tráfego em segundo plano |
| Visual | Temas personalizáveis do app e do terminal |
| Distribuição | GitHub Releases: AppImage, `.deb`, instalador Windows |
| Atualização | Automática com verificação de assinatura no AppImage e no Windows; o `.deb` só avisa |
| Importação de outros apps | Não há; o catálogo é próprio |

## Metas mensuráveis

- Reconectar em menos de 2 s depois de a rede voltar.
- Latência de entrada igual ou menor que a do VNC Viewer na mesma máquina e rede.
- Menos de 100 MB de memória com uma sessão de três colunas aberta.

## Limitações conhecidas

- VeNCrypt sem certificado (TLSNone, TLSVnc, TLSPlain) não é suportado; o cliente cai para None ou VNC auth, ou usa o túnel SSH.
- SFTP seguir o terminal depende de o shell remoto emitir OSC 7; o bash dos PDVs Econect não emite.
- Arrastar da árvore SFTP para o gerenciador de arquivos não é possível com o `winit`, que não inicia arrasto para fora da janela; soltar arquivos vindos do gerenciador funciona no X11, não no Wayland.
- O terminal não repassa cliques do mouse a programas remotos; a roda vira setas na tela alternativa.
- Instalador Windows sem certificado de assinatura de código gera alerta do SmartScreen.

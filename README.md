# Trinect

Cliente de acesso remoto que abre VNC, SSH e SFTP do mesmo host numa única janela, para Linux e Windows.

Em desenvolvimento: a versão atual conecta por VNC (RFB 3.3, 3.7 e 3.8; autenticação None, VNC, VeNCrypt com certificado e RSA-AES do RealVNC; codificações Raw, CopyRect, Hextile, ZRLE e Tight), direto ou pelo túnel SSH, com reconexão automática e área de transferência, e guarda as conexões num catálogo com grupos, tags e busca. O escopo completo da v0.1 está em [docs/VISAO.md](docs/VISAO.md) e as fases em [docs/ROADMAP.md](docs/ROADMAP.md).

## Requisitos

- Rust 1.89 ou mais novo.
- Linux: bibliotecas de desenvolvimento de Wayland, X11 e OpenGL (`libwayland-dev`, `libxkbcommon-dev`, `libgl-dev` no Debian); para guardar senhas, um serviço Secret Service na sessão (GNOME Keyring ou KWallet).

## Instalação

Cada versão publicada em [Releases](https://github.com/lucaswotta/trinect/releases) traz:

| Arquivo | Uso |
|---------|-----|
| `trinect_<versão>_amd64.deb` | Debian e Ubuntu: `sudo apt install ./trinect_<versão>_amd64.deb` |
| `trinect-<versão>-x86_64.AppImage` | Outras distribuições Linux: `chmod +x` e executar |
| `trinect-<versão>-linux-x86_64.tar.gz` | Binário avulso para Linux, com o `.desktop` e o ícone |
| `trinect-<versão>-windows-x86_64-setup.exe` | Instalador para Windows, sem pedir administrador |
| `trinect-<versão>-windows-x86_64.zip` | Windows portátil |
| `SHA256SUMS.txt` | Hash de cada arquivo: `sha256sum -c SHA256SUMS.txt --ignore-missing` |

Os pacotes Linux pedem glibc 2.35 ou mais nova (Ubuntu 22.04, Debian 12). As mudanças de cada versão estão em [CHANGELOG.md](CHANGELOG.md).

Para compilar:

```bash
cargo build --release
```

O binário fica em `target/release/trinect`.

## Uso

Sem argumento, o app abre o catálogo de conexões: grupos à esquerda, conexões à direita e busca no topo, que exige cada palavra digitada no nome, host, grupo ou tag ("norte 02" acha a estacao-02 do grupo Filial Norte). Duplo clique ou Enter abre a conexão; o botão direito edita, duplica, move ou exclui.

Cada conexão marca os serviços que usa (SFTP, VNC e SSH), com porta, usuário e credencial. SFTP e terminal usam a mesma conexão SSH, e o VNC vai pelo túnel dela por padrão. A sessão abre uma coluna por serviço marcado, cada uma minimizável.

| Arquivo | Conteúdo |
|---------|----------|
| `catalog.toml` | Conexões e grupos, sem senhas |
| `preferences.toml` | Idioma, tema, tecla que solta o teclado, qualidade do VNC, qualidade das telas do mural, reconexão, caminhos do SSH |
| `known_hosts` | Chaves de host aceitas, separadas das do `ssh` do sistema |

Os arquivos ficam em `~/.config/trinect` no Linux e em `%APPDATA%\trinect` no Windows. As senhas vão para o cofre do sistema (Secret Service no Linux, Credential Manager no Windows). "Exportar catálogo…", no menu "…" do catálogo, grava o catálogo sem senhas em outro arquivo.

Conexão rápida, sem salvar nada:

```bash
trinect 192.0.2.5:1
trinect --ssh root 192.0.2.5
```

O endereço aceita `host` (display 0, porta 5900), `host:N` (display N, ou porta N quando N >= 100) e `host::PORTA`. Com `--ssh USUÁRIO` o VNC vai pelo túnel SSH; as senhas são pedidas na janela, nunca na linha de comando.

Na tela remota, clique para enviar teclado e mouse; o Ctrl direito libera o teclado (configurável: Ctrl direito, F9 a F12 ou Pause). Quando o servidor informa mais de um monitor (ExtendedDesktopSize), a barra da sessão ganha um seletor que mostra só o monitor escolhido, ampliado na coluna VNC.

A vista Grade do catálogo mostra a última imagem guardada de cada conexão VNC, gravada ao fechar a sessão. "Abrir no mural", com conexões selecionadas, mostra até 9 telas ao vivo, só para olhar: cada uma é uma conexão VNC (pelo túnel SSH quando a conexão o usa) que não envia teclado nem mouse, com taxa de 0,5 a 5 quadros/s (1 por padrão) e a qualidade definida em Configurações. Fechar o mural desconecta todas.

Na coluna SFTP, a árvore abre na pasta de login e segue o `cd` do terminal quando o shell emite OSC 7. O botão direito num item baixa, renomeia, muda permissões e dono, copia o caminho ou exclui; duplo clique numa pasta a torna raiz, e num arquivo o abre no programa do sistema para aquele tipo, reenviando a cada salvamento. Arquivos e pastas soltos na coluna vindos do gerenciador de arquivos vão para a pasta selecionada; um item arrastado da árvore para o terminal cola o caminho completo. As transferências passam por `<nome>.part` e, se a conexão cair, recomeçam do byte onde pararam.

Para testar um servidor sem abrir a janela:

```bash
cargo run -p trinect-rfb --example probe -- 192.0.2.5:5901 SENHA
```

## Estrutura

| Crate | Conteúdo |
|-------|----------|
| `trinect-rfb` | Cliente RFB assíncrono (Tokio), sem dependência de interface |
| `trinect-ssh` | Cliente SSH sobre `russh`: autenticação, `known_hosts` próprio, túnel, shell e SFTP com fila de transferências |
| `trinect` | Aplicativo `egui` |

## Limitações

- Arrastar da árvore SFTP para o gerenciador de arquivos não existe: o `winit` não inicia arrasto para fora da janela. "Baixar" grava na pasta de downloads, que o botão "abrir" mostra.
- Soltar arquivos do gerenciador na coluna SFTP funciona no X11 e não numa sessão Wayland, onde o `winit` não recebe arrasto; no Wayland, use "enviar" ou rode com `WAYLAND_DISPLAY` vazio para abrir pelo XWayland. No Windows não foi verificado.
- `chown` usa números de usuário e grupo: o SFTP versão 3 não leva nomes.
- Datas de arquivos remotos aparecem em UTC.
- Um arquivo aberto no editor local deixa de ser reenviado quando a sessão fecha; a cópia local é apagada junto.
- Sem Secret Service na sessão, as senhas não são guardadas e a conexão é tentada sem elas.
- VeNCrypt sem certificado (TLSNone, TLSVnc, TLSPlain) não é suportado.
- RSA-AES em duas etapas do RealVNC (tipos 13 e 133) não é suportado: a especificação não descreve o formato.
- No GNOME Wayland, capturar Alt+Tab e Super pede permissão na primeira vez.
- Duas conexões novas do mural com chave de host desconhecida ao mesmo tempo: só a última pergunta fica na tela, e a outra é recusada até o mural ser aberto de novo.
- O mural guarda cada tela inteira em memória antes de reduzi-la: 9 telas de 1024x768 somam cerca de 27 MB.
- Sem o túnel SSH, o tráfego VNC só é criptografado com VeNCrypt X509 ou RSA-AES (tipos 5 e 129).

## Licença

MIT ou Apache-2.0, à escolha de quem usa.

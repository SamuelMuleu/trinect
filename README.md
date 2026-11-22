# ShellView

Cliente de acesso remoto que abre VNC, SSH e SFTP do mesmo host numa única janela, para Linux e Windows.

Em desenvolvimento: a versão atual conecta por VNC (RFB 3.3, 3.7 e 3.8; autenticação None, VNC e VeNCrypt com certificado; codificações Raw, CopyRect, Hextile, ZRLE e Tight), direto ou pelo túnel SSH, com reconexão automática e área de transferência, e guarda as conexões num catálogo com pastas, tags e busca. O escopo completo da v0.1 está em [docs/VISAO.md](docs/VISAO.md) e as fases em [docs/ROADMAP.md](docs/ROADMAP.md).

## Requisitos

- Rust 1.89 ou mais novo.
- Linux: bibliotecas de desenvolvimento de Wayland, X11 e OpenGL (`libwayland-dev`, `libxkbcommon-dev`, `libgl-dev` no Debian); para guardar senhas, um serviço Secret Service na sessão (GNOME Keyring ou KWallet).

## Instalação

```bash
cargo build --release
```

O binário fica em `target/release/shellview`.

## Uso

Sem argumento, o app abre o catálogo de conexões: pastas à esquerda, conexões à direita e busca no topo, que exige cada palavra digitada no nome, host, pasta ou tag ("117 301" acha o PDV 301 da Loja 117). Duplo clique ou Enter abre a conexão; o botão direito edita, duplica, move ou exclui.

Cada conexão marca os serviços que usa (SFTP, VNC e SSH), com porta, usuário e credencial. SFTP e terminal usam a mesma conexão SSH, e o VNC vai pelo túnel dela por padrão. A sessão abre uma coluna por serviço marcado, cada uma minimizável.

| Arquivo | Conteúdo |
|---------|----------|
| `catalog.toml` | Conexões e pastas, sem senhas |
| `preferences.toml` | Idioma, tema, tecla que solta o teclado, qualidade do VNC, reconexão, caminhos do SSH |
| `known_hosts` | Chaves de host aceitas, separadas das do `ssh` do sistema |

Os arquivos ficam em `~/.config/shellview` no Linux e em `%APPDATA%\shellview` no Windows. As senhas vão para o cofre do sistema (Secret Service no Linux, Credential Manager no Windows). "Arquivo > Exportar catálogo" grava o catálogo sem senhas em outro arquivo.

Conexão rápida, sem salvar nada:

```bash
shellview 10.0.0.5:1
shellview --ssh root 10.0.0.5
```

O endereço aceita `host` (display 0, porta 5900), `host:N` (display N, ou porta N quando N >= 100) e `host::PORTA`. Com `--ssh USUÁRIO` o VNC vai pelo túnel SSH; as senhas são pedidas na janela, nunca na linha de comando.

Na tela remota, clique para enviar teclado e mouse; `F8` (configurável) devolve o teclado ao ShellView.

Para testar um servidor sem abrir a janela:

```bash
cargo run -p shellview-rfb --example probe -- 10.0.0.5:5901 SENHA
```

## Estrutura

| Crate | Conteúdo |
|-------|----------|
| `shellview-rfb` | Cliente RFB assíncrono (Tokio), sem dependência de interface |
| `shellview-ssh` | Cliente SSH sobre `russh`: autenticação, `known_hosts` próprio e túnel |
| `shellview` | Aplicativo `egui` |

## Limitações

- As colunas de terminal SSH e SFTP ainda não têm conteúdo (fases 3 e 4).
- Sem Secret Service na sessão, as senhas não são guardadas e a conexão é tentada sem elas.
- VeNCrypt sem certificado (TLSNone, TLSVnc, TLSPlain) não é suportado.
- No GNOME Wayland, capturar Alt+Tab e Super pede permissão na primeira vez.
- Sem o túnel SSH, o tráfego VNC só é criptografado com VeNCrypt X509.

## Licença

MIT ou Apache-2.0, à escolha de quem usa.

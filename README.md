# ShellView

Cliente de acesso remoto que abre VNC, SSH e SFTP do mesmo host numa única janela, para Linux e Windows.

Em desenvolvimento: a versão atual conecta por VNC (RFB 3.3, 3.7 e 3.8; autenticação None, VNC e VeNCrypt com certificado; codificações Raw, CopyRect, Hextile, ZRLE e Tight), com reconexão automática e área de transferência. O escopo completo da v0.1 está em [docs/VISAO.md](docs/VISAO.md) e as fases em [docs/ROADMAP.md](docs/ROADMAP.md).

## Requisitos

- Rust 1.85 ou mais novo.
- Linux: bibliotecas de desenvolvimento de Wayland, X11 e OpenGL (`libwayland-dev`, `libxkbcommon-dev`, `libgl-dev` no Debian).

## Instalação

```bash
cargo build --release
```

O binário fica em `target/release/shellview`.

## Uso

```bash
shellview 10.0.0.5:1
```

O endereço aceita `host` (display 0, porta 5900), `host:N` (display N, ou porta N quando N >= 100) e `host::PORTA`. Sem argumento, o app abre o formulário de conexão.

Na tela remota, clique para enviar teclado e mouse; `F8` devolve o teclado ao ShellView. As colunas SFTP e SSH abrem pela barra superior.

Para testar um servidor sem abrir a janela:

```bash
cargo run -p shellview-rfb --example probe -- 10.0.0.5:5901 SENHA
```

## Estrutura

| Crate | Conteúdo |
|-------|----------|
| `shellview-rfb` | Cliente RFB assíncrono (Tokio), sem dependência de interface |
| `shellview` | Aplicativo `egui` |

## Limitações

- SSH e SFTP ainda não existem.
- VeNCrypt sem certificado (TLSNone, TLSVnc, TLSPlain) não é suportado.
- No GNOME Wayland, capturar Alt+Tab e Super pede permissão na primeira vez.
- O tráfego VNC não é criptografado até existir o túnel SSH.

## Licença

MIT ou Apache-2.0, à escolha de quem usa.

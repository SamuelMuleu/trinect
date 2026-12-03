# Revisão de copy

Proposta de mudanças nos textos da interface e no README, segundo [guia.md](guia.md). Só entra o que muda. Os textos em inglês mudam no mesmo sentido; a coluna "en" traz o proposto quando a frase muda de estrutura.

Ordem: primeiro o que está errado ou enganoso, depois erros e confirmações que confundem, depois termos, depois formatação.

## 1. Texto errado ou enganoso

| # | Chave | Atual | Proposto | en | Motivo |
|---|---|---|---|---|---|
| 1 | `settings-language-hint` | A troca de idioma vale ao reabrir o shellview. | A troca vale na hora. | The change applies right away. | `sync_language` (`main.rs`) aplica o idioma no quadro seguinte; o texto manda reabrir sem precisar. |
| 2 | `catalog-form-tunnel-disabled` | Indisponível: o túnel usa a conexão SSH. Marque SFTP ou SSH em Geral. Sem o túnel a tela trafega sem cifra. | Indisponível: o túnel usa a conexão SSH; marque SFTP ou SSH em Geral. Sem o túnel, a tela só vai cifrada se o servidor VNC usar VeNCrypt X509 ou RSA-AES. | Unavailable: the tunnel uses the SSH connection; check SFTP or SSH in General. Without the tunnel, the screen is encrypted only if the VNC server uses VeNCrypt X509 or RSA-AES. | Com RSA-AES e VeNCrypt X509 o VNC direto é cifrado (`session-vnc-encrypted`). |
| 3 | `settings-shortcut-fixed-note` | Setas, Enter, Esc, Delete e Ctrl+1 a 9 são fixos. Evite F8 para liberar o teclado, com o motivo tirado do caso de origem. | Setas, Enter, Esc, Delete e Ctrl+1 a 9 são fixos. | Arrows, Enter, Esc, Delete and Ctrl+1 to 9 are fixed. | F8 nem está entre as teclas oferecidas (`RELEASE_KEYS` em `prefs.rs`), e o motivo vinha do caso de origem, não do produto. |
| 4 | `settings-thumbnail-quality` | Miniaturas da grade | Telas do mural | Wall screens | A qualidade é usada só pelo mural (`wall.rs:258`); a Grade mostra imagens guardadas. |
| 5 | `settings-thumbnail-params` | JPEG { $jpeg }, compressão { $compression }, até { $width } px de largura; também muda na própria grade | JPEG { $jpeg }, compressão { $compression }, até { $width } px de largura | JPEG { $jpeg }, compression { $compression }, up to { $width } px wide | O mural troca a taxa, não a qualidade; a grade não troca nenhuma. |
| 6 | `session-ssh-failed` | { $name } abriu só com a tela, direto na porta do VNC: { $reason }. Clique em SFTP ou SSH no cabeçalho para configurar. | { $reason }. A tela de { $name } abriu direto na porta do VNC, sem túnel. Clique em SFTP ou SSH no cabeçalho para ver o motivo. | { $reason }. The screen of { $name } opened straight on the VNC port, without the tunnel. Click SFTP or SSH in the header to see why. | A causa vinha depois de "direto na porta do VNC" e parecia explicar a tela. O clique abre a ajuda da coluna, não uma configuração. `$reason` já começa com "SSH:" (ver 28a). |
| 7 | `session-vnc-failed` | { $name } abriu sem a tela: { $reason }. Terminal e arquivos seguem disponíveis. | A tela de { $name } não abriu: { $reason }. Terminal e arquivos seguem disponíveis. | The screen of { $name } did not open: { $reason }. The terminal and the files are still available. | Começa pelo que falhou. |
| 8 | `app-key-changed-confirm` | … a nova será pedida para conferência. | … a nova vai aparecer para conferência. | (sem mudança) | Nada é pedido: a chave nova é mostrada na janela de chave desconhecida. |
| 9 | `app-imported` | …; a senha fica por cadastrar / as senhas ficam por cadastrar | …; a senha é pedida ao conectar / as senhas são pedidas ao conectar | …; the password is asked on connecting / passwords are asked on connecting | É o que acontece, e é o que diz `import-passwords`. |
| 10 | `team-remove-text` | As { $count } conexões deste catálogo somem do ShellView. Nada muda na origem; dá para adicionar de novo. | { $count -> [0] O catálogo sai da lateral. [one] O catálogo e a conexão dele saem da lateral. *[other] O catálogo e as { $count } conexões dele saem da lateral. } Nada muda na origem; dá para adicionar de novo. | { $count -> [0] The catalog leaves the sidebar. [one] The catalog and its connection leave the sidebar. *[other] The catalog and its { $count } connections leave the sidebar. } Nothing changes at the source; you can add it again. | "As 1 conexões"; e o nome do app some do texto. |
| 11 | `group-credential-note` | Valem para as conexões deste grupo e dos subgrupos que marcarem "herdar". Cada conexão pode sobrescrever. | Valem para as conexões que herdam, neste grupo e nos subgrupos. Cada conexão pode sobrescrever. | They apply to the connections that inherit, in this group and its subgroups. Each connection can override them. | Quem marca herdar é a conexão, não o subgrupo. |
| 12 | `README.md` | `F8` (configurável) devolve o teclado ao ShellView | Ctrl direito (configurável: Ctrl direito, F9 a F12 ou Pause) libera o teclado | — | O padrão é `ControlRight` (`prefs.rs:126`) e F8 não é oferecido. |
| 13a | `catalog-search-hint` | Buscar nome, host ou #tag, ou conectar a usuario@host | Buscar ou conectar a usuário@host | Search or connect to user@host | Cortado em 1280 px nos dois idiomas ("…ou conec…"); a dica do campo já explica nome, host e #tag. |
| 13 | `README.md` | "Grade" no catálogo abre miniaturas ao vivo … taxa de 1 quadro a cada 5 s a 5 quadros/s … | A Grade mostra a última imagem guardada de cada conexão. O mural abre até 9 telas ao vivo, só para olhar, de 0,5 a 5 quadros/s (1 por padrão) | — | A Grade não é ao vivo; o ao vivo é o mural (`wall.rs`). |

## 2. Contagens sem plural

Em pt-BR a categoria `[one]` também pega o zero. As mensagens abaixo mostram "1 selecionadas", "as 1 telas" ou "0 máquina marcada".

| # | Chave | Atual | Proposto |
|---|---|---|---|
| 14 | `catalog-picked`, `catalog-status-picked` | { $count } selecionadas | { $count -> [one] 1 selecionada *[other] { $count } selecionadas } |
| 15 | `sftp-selected` | { $count } selecionados | { $count -> [one] 1 selecionado *[other] { $count } selecionados } |
| 16 | `multi-picked` | [one] 1 máquina marcada (vale para 0) | [0] Nenhuma máquina marcada, [one] 1 máquina marcada, *[other] … (en: `[0] No machine picked`) |
| 17 | `wall-close-hint`, `wall-tab-close` | Desconecta as { $count } telas | [one] Desconecta a tela / *[other] Desconecta as { $count } telas (idem no fechar o mural) |
| 17a | `catalog-down-one-after` | não respondeu. (com "a porta 22 e a porta 5900") | { $count -> [one] não respondeu. *[other] não responderam. } (o código passa o número de portas) |
| 18 | `multi-summary-skipped`, `team-ro-left-out`, `wall-ask-skipped`, `catalog-tags-title`, `catalog-tags-changed` | { $count } não executadas / ficaram de fora / Tags de { $count } conexões | seletor `[one]`/`*[other]` em cada uma |

## 3. Erros e avisos que confundem

| # | Chave | Atual | Proposto | Motivo |
|---|---|---|---|---|
| 19 | `sftp-error-failure` | o servidor recusou sem dizer o motivo (o nome já existe ou a pasta não está vazia?) | o servidor recusou sem dar o motivo; causas comuns: o nome já existe ou a pasta não está vazia | Pergunta dentro de erro; vira lista de causas. |
| 20 | `lost-gave-up` | Parou após { $max } tentativas. | Sem conexão após { $max } tentativas. | Não diz quem parou. |
| 21 | `failure-stopped` | tentativas paradas | tentativas interrompidas | Particípio estranho. |
| 22 | `catalog-down-wait` | A conexão deve esperar { $seconds } s e falhar. | Conectar agora deve levar { $seconds } s e falhar. | "A conexão deve esperar" soa como ordem. |
| 23 | `catalog-group-no-direct` | Sem conexões diretas: verifique um subgrupo. | Este grupo só tem subgrupos: verifique um deles. | "Conexão direta" já é termo do salto. |
| 24 | `editor-detect-tunnel` | Sem resposta direta a tela ainda pode abrir pelo túnel SSH, o que só se vê ao conectar; se não abrir, a sessão segue com terminal e arquivos. | A porta VNC não respondeu direto, mas a tela ainda pode abrir pelo túnel SSH; só dá para saber ao conectar. Se não abrir, a sessão segue com terminal e arquivos. | Falta sujeito e vírgula; lido como "sem resposta direta à tela". |
| 25 | `editor-detect-no-ssh` | Sem SSH esta máquina não tem SFTP nem terminal: para ela vale só VNC marcado. | Sem SSH, esta máquina não tem SFTP nem terminal: marque só VNC. | Instrução direta. |
| 26 | `editor-inherit-own` | Credencial própria. { $group } tem uma padrão. | Credencial própria; { $group } tem credenciais padrão. | "uma padrão" não fecha. |
| 27 | `group-credential-count` | Hoje 1 conexão herda. | 1 conexão herda. | "Hoje" sugere data. |
| 27a | `catalog-last-never` | nunca aberta | nunca | A barra de status mostra "último acesso nunca aberta" (en: "last opened never opened"). Na coluna "Último acesso", "nunca" basta. |
| 28 | `settings-privacy-note` | Por conta própria, ele só acessa a rede … | Sozinho, o app só acessa a rede para testar se as máquinas do catálogo respondem (abre e fecha uma conexão TCP) e não procura atualizações. Fora isso, abre as conexões que você pede e sincroniza o catálogo da equipe quando você manda. Senhas ficam no cofre do sistema, nunca no catálogo nem nas preferências. | "ele" sem referente na tela. |

| 28a | `main.rs` (texto montado no código) | SSH 192.0.2.11: tempo esgotado ao conectar em 192.0.2.11:22. VNC tempo esgotado ao conectar em 192.0.2.11:5900 | SSH: tempo esgotado ao conectar em 192.0.2.11:22. VNC: tempo esgotado ao conectar em 192.0.2.11:5900 | O host aparece duas vezes e falta os dois-pontos depois de VNC. Captura `04-sessao-falha`. |

## 4. Termos

| # | Chave | Atual | Proposto | Motivo |
|---|---|---|---|---|
| 29 | `catalog-state-up`, `catalog-state-up-short`, `catalog-sum-up` | Ligado / ligado / ligada(s) | No ar / no ar / no ar | O par é "fora do ar"; "ligado" é usado em opções (Só ver: ligado). |
| 30 | `catalog-form-passphrase` | Frase-senha | Senha da chave | Igual a `editor-key-passphrase`. |
| 31 | `catalog-form-key-file-hint` | opcional; o agent é tentado antes | opcional; o agente SSH é tentado antes | Termo do glossário. |
| 32 | `editor-inherit-agent`, `group-credential-agent` | ssh-agent / (ssh-agent) | agente SSH / sem o parêntese | Idem. |
| 33 | `editor-jump-other`, `editor-jump-invalid`, `editor-jump-other-hint` | usuario@host | usuário@host | `opener-hint` já usa acento. |
| 34 | en: `editor-inherit-password`, `group-credential-password-hint`, `settings-privacy-note`, `settings-data-note`, `catalog-form-saved-hint` e demais | keyring | system vault / vault | O en mistura "keyring" e "vault" para o mesmo cofre. |
| 35 | 15 chaves com "shellview" ou "ShellView" | shellview, ShellView | `{ -app-name }` | O app muda de nome; o termo fica num lugar só (`app.ftl`). Inclui `catalog-wordmark`, `form-usage`, `sheet-about`, `theme-shellview-*`, `terminal-log-header`, `settings-theme-import-hint`. |
| 36 | `README.md` | pastas | grupos | Termo da interface. |

## 5. Exemplos do caso de origem

O produto é genérico; os exemplos não devem depender do caso de origem.

| # | Chave | Atual | Proposto |
|---|---|---|---|
| 37 | `editor-forwards-empty` | … com o banco da máquina do caso de origem. | … para abrir daqui o PostgreSQL do servidor. |
| 38 | `catalog-form-host-hint` | 192.0.2.10 e um host do caso de origem | 192.0.2.10 ou srv01.exemplo.lan |
| 39 | `catalog-search-tooltip` | tag do caso de origem | #linux olha só as tags |
| 40 | `README.md` | exemplo com máquina e grupo do caso de origem | "norte 02" acha a estacao-02 do grupo Filial Norte |

## 6. Formatação

| # | Chave | Atual | Proposto |
|---|---|---|---|
| 41 | `quick-nothing-saved`, `settings-shortcut-conflict`, `settings-shortcut-none`, `settings-check-manual-hint`, `editor-ports-note`, `import-mremoteng-encrypted`, `vnc-proprietary-security`, `wall-ask-down` | aspas retas "…" | aspas curvas “…”, como no resto |

## Fora desta revisão

- Textos cortados: nas telas capturadas em 1280×800 (catálogo, editor, configurações, sessão com falha, fora do ar) o único cortado foi o campo de busca (13a). Mural, executar em várias e SFTP não foram abertos: precisam de máquina VNC e SSH no ar.
- Nomes das chaves (`catalog-new-folder` para "Novo grupo") ficam como estão: mudar a chave mexe em código das outras sessões.

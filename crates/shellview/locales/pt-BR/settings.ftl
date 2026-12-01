# Tela de configurações, opções das preferências e nomes dos temas.

settings-title = Configurações
settings-language = Idioma
language-system = Do sistema
language-pt-br = Português (Brasil)
language-en = English
settings-release-key = Tecla que solta o teclado

settings-appearance = Aparência
settings-app-theme = Tema do app
settings-terminal-theme = Tema do terminal
settings-theme-copy = Copiar
settings-theme-delete = Excluir
settings-theme-name = Nome
settings-theme-name-taken = nome vazio ou já usado
settings-theme-dark-base = Base escura
settings-theme-background = Fundo
settings-theme-surface = Janelas e menus
settings-theme-text = Texto
settings-theme-accent = Destaque
settings-theme-normal-colors = Cores normais
settings-theme-bright-colors = Cores brilhantes
settings-theme-cursor = Cursor
settings-theme-selection = Seleção
settings-theme-hint = Os temas prontos não mudam: copie um para editar. As mudanças valem na hora, inclusive na sessão aberta.
theme-system = Do sistema
theme-light = Claro
theme-dark = Escuro
theme-high-contrast = Alto contraste
theme-shellview-dark = shellview escuro
theme-shellview-light = shellview claro

settings-jpeg-quality = Qualidade JPEG
settings-lossless = sem perdas
settings-jpeg-hint = 0 menor, 9 melhor
settings-compression = Compressão
settings-server-default = a do servidor
settings-compression-hint = 0 rápida, 9 menor
settings-auto-reconnect = Reconexão automática
settings-auto-reconnect-hint = reconectar quando a rede cair

settings-thumbnails = Grade de miniaturas
settings-thumbnail-rate = Taxa
settings-thumbnail-quality = Qualidade
settings-thumbnail-params = JPEG { $jpeg }, compressão { $compression }, até { $width } px de largura; também muda na própria grade
rate-every-5-seconds = 1 quadro a cada 5 s
rate-every-2-seconds = 1 quadro a cada 2 s
rate-per-second = 1 quadro/s
rate-twice-per-second = 2 quadros/s
rate-five-per-second = 5 quadros/s
quality-minimal = Mínima
quality-low = Baixa
quality-medium = Média
quality-high = Alta

settings-known-hosts = Arquivo known_hosts
settings-keys-dir = Pasta das chaves
settings-keys-dir-hint = Chaves com caminho relativo nas conexões são procuradas na pasta das chaves.

settings-terminal = Terminal
settings-font = Fonte
settings-default-font = Padrão (Hack)
settings-reading-fonts = lendo as fontes instaladas
settings-font-count = { $count ->
    [1] 1 fonte monoespaçada
   *[other] { $count } fontes monoespaçadas
}
settings-font-size = Tamanho
settings-scrollback = Histórico
settings-lines = linhas
settings-terminal-hint = Fonte e histórico valem também para os terminais abertos.

settings-host-keys = Chaves de host salvas
settings-no-config-dir = Sem pasta de configuração: defina HOME ou APPDATA.
settings-no-host-keys = Nenhuma chave salva ainda. A primeira conexão SSH a cada host pergunta e grava aqui.
settings-host = Host
settings-algorithm = Algoritmo
settings-fingerprint = Impressão digital
settings-remove = Remover
settings-remove-hint = A próxima conexão volta a perguntar
key-control-right = Ctrl direito

shortcut-search = Buscar no catálogo ou conectar a um host
shortcut-new = Nova conexão
shortcut-sidebar = Lateral: recolher no catálogo, mostrar ou esconder na sessão
shortcut-undo = Desfazer o último mover, excluir ou importar
shortcut-select-all = Selecionar todas as visíveis
shortcut-edit = Editar a conexão ou renomear o grupo
shortcut-cycle = Passar o foco para a próxima coluna
shortcut-group-general = Geral
shortcut-group-catalog = Catálogo
shortcut-group-sessions = Sessões
settings-shortcuts = Atalhos
settings-shortcut-record = Aperte as teclas… Esc cancela
settings-shortcut-default = Padrão
settings-shortcut-reset-all = Restaurar todos
settings-shortcut-swap = Trocar
settings-shortcut-conflict = { $combo } já é de "{ $action }".
settings-shortcut-release = { $combo } libera o teclado capturado; escolha outra.
settings-shortcut-fixed = { $combo } é fixa: serve para digitar, andar nas listas ou trocar de sessão.
settings-shortcut-system = { $combo } é reservada pelo sistema: pode nunca chegar ao shellview.
settings-shortcut-ctrl-alt = Com a tela VNC capturada, { $combo } vai para a máquina remota, não para o shellview.
settings-shortcut-fixed-note = Setas, Enter, Esc, Delete e Ctrl+1 a 9 são fixos.
settings-theme-text-weak = Texto fraco
settings-theme-panel = Painel
settings-theme-contrast = Contraste
settings-theme-contrast-ok = Todos os pares passam do mínimo.
settings-theme-contrast-fail = { $pair }: { $ratio } (mínimo { $minimum })
settings-theme-export = Exportar TOML
settings-theme-exported = Tema salvo em { $path }.
settings-theme-no-home = Sem pasta pessoal para salvar o tema.
settings-theme-import = Importar tema
settings-theme-import-hint = ~/tema.shellview-theme.toml
settings-theme-import-button = Importar
settings-theme-imported = Tema { $name } importado e aplicado.
settings-theme-import-contrast = Tema recusado: { $count ->
    [one] um par fica
   *[other] { $count } pares ficam
} abaixo do mínimo de contraste ({ $pairs }).
settings-pane-catalog = Catálogo
settings-pane-session = Sessão
settings-pane-keyboard = Teclado
settings-pane-team = Equipe
settings-pane-updates = Atualizações
settings-pane-privacy = Privacidade
settings-pane-diagnostics = Diagnóstico
settings-pane-about = Sobre
settings-team-note = Catálogo da equipe: um arquivo TOML numa pasta compartilhada ou num repositório git, sincronizado só quando você pede. Senhas nunca vão nem vêm. Chega na fase F6.
settings-version = Versão { $version }
settings-updates-note = O shellview não consulta a rede para buscar atualizações. As versões novas ficam no GitHub Releases do projeto.
settings-privacy-note = O shellview não envia dados de uso. Senhas ficam no cofre do sistema, nunca no catálogo nem nas preferências.
settings-diagnostics-note = O log vai para a saída de erro; RUST_LOG=debug mostra cada passo das conexões.
settings-about-description = Cliente de acesso remoto que junta VNC, SSH e SFTP para o mesmo host numa janela.
settings-about-version = Versão
settings-about-license = Licença
settings-about-repository = Repositório
settings-theme-create = Criar tema…
settings-theme-edit = Editar tema
settings-theme-follow-system = Acompanhar o tema do sistema
theme-editor-title = Tema personalizado
theme-editor-base = Base
theme-editor-base-dark = Escura
theme-editor-base-light = Clara
theme-editor-scrim-opacity = Opacidade do véu
theme-editor-group-surfaces = Superfícies
theme-editor-group-lines = Linhas
theme-editor-group-text = Texto
theme-editor-group-accent = Destaque
theme-editor-group-states = Estados
theme-editor-editing = Editando
theme-editor-duplicate = Duplicar
theme-editor-save = Salvar
theme-editor-saved = Tema { $name } salvo e aplicado.
theme-editor-name-empty = Dê um nome ao tema.
theme-editor-contrast-ok = Todos os { $count } pares passam do mínimo.
theme-editor-contrast-fails = { $count ->
    [one] 1 par abaixo do mínimo
   *[other] { $count } pares abaixo do mínimo
}
theme-editor-confirm = { $count ->
    [one] 1 par fica abaixo do mínimo de contraste. Salvar de novo grava assim mesmo.
   *[other] { $count } pares ficam abaixo do mínimo de contraste. Salvar de novo grava assim mesmo.
}
theme-editor-preview-all = Todas
theme-editor-preview-stores = Lojas
theme-editor-preview-servers = Servidores
theme-editor-preview-new = Nova conexão
theme-editor-preview-search = Buscar
theme-editor-preview-down = Fora do ar
theme-editor-preview-ssh = Só SSH
theme-editor-preview-accent = Destaque
settings-layout-title = Layout padrão
settings-layout-sftp-width = Largura do SFTP
settings-layout-ssh-width = Largura do SSH
settings-layout-hint = A tela VNC fica com o resto da largura.
settings-narrow-title = Janela estreita
settings-layout-sftp-height = Altura do SFTP
settings-layout-ssh-height = Altura do SSH
settings-narrow-hint = Sem largura para as colunas lado a lado, elas ficam uma embaixo da outra.
settings-layout-restore = Restaurar o layout padrão…
settings-layout-restore-text = SFTP com { $sftp } px, SSH com { $ssh } px e alturas de fábrica no modo empilhado.
settings-restore-title = Restaurar
settings-restore-button = Restaurar configurações padrão…
settings-restore-reset = Voltam ao padrão: tema, idioma, atalhos, layout, terminal, miniaturas, VNC e SSH.
settings-restore-kept = Ficam como estão: catálogo, senhas no cofre, chaves de host conhecidas e temas que você criou.
settings-restore-confirm = Restaurar
settings-pane-commands = Comandos
settings-commands-note = Aparecem no botão Comandos do terminal. Os de um grupo valem para as conexões dele e dos subgrupos.
settings-commands-danger = Ao executar, comandos com sudo, rm, reboot, shutdown, mkfs, dd ou systemctl restart sempre pedem confirmação.
settings-command-delete = Excluir o comando { $name }
settings-command-run = Executar
settings-command-paste = Só colar no prompt
settings-command-mode = Ao escolher o comando
settings-command-confirm = Pedir confirmação
settings-command-confirm-hint = Pedir confirmação antes de rodar
settings-command-confirm-paste = Colar não executa: você confere antes do Enter
settings-command-confirm-always = Sempre pede: o comando tem { $words }
settings-command-add = Comando
settings-command-new = Novo comando
settings-command-deleted = Comando { $name } excluído.

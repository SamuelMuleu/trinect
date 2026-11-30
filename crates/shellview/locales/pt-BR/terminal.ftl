# terminal
terminal-tab-title = Terminal { $number }
terminal-tab-closed = { $title } (encerrado)
terminal-close-tab = Fechar a aba
terminal-new-tab = Nova aba na mesma conexão
terminal-log = log
terminal-log-recording = Gravando em { $path }
terminal-log-hint = Gravar a saída desta aba em arquivo de texto
terminal-search = buscar
terminal-search-shortcut = Ctrl+Shift+F
terminal-no-tabs = Nenhuma aba aberta. Use + para abrir um terminal.
terminal-opening = Abrindo o terminal…
terminal-no-log-dir = sem pasta de dados para o log
terminal-log-not-created = log não criado em { $dir }: { $error }
terminal-log-interrupted = log interrompido: { $error }
terminal-log-header = # ShellView: { $name }, início { $stamp } UTC
terminal-not-opened = Terminal não aberto: { $error }
terminal-connection-lost = Conexão perdida: { $error }
terminal-shell-exited-code = Shell encerrado (código { $code })
terminal-shell-exited = Shell encerrado
terminal-reason-and-error = { $reason }; { $error }
terminal-link-hint-url = Ctrl+clique abre no navegador
terminal-link-hint-host = Ctrl+clique oferece conexão rápida a { $host }
terminal-search-hint = Buscar no histórico
terminal-search-previous = Anterior (Enter)
terminal-search-next = Próxima (Shift+Enter)
terminal-search-close = Fechar a busca (Esc)
terminal-search-not-found = nada encontrado
terminal-quick-connect = Conexão rápida a { $host } (nova janela)
terminal-copy = Copiar
terminal-more-tabs = { $count ->
    [one] Mais 1 terminal
   *[other] Mais { $count } terminais
}

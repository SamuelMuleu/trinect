# vnc
grid-back = ← Voltar
grid-title = Grade
grid-connection-count = { $count ->
    [1] 1 conexão VNC
   *[other] { $count } conexões VNC
}
grid-quality = Qualidade { $quality }
grid-click-hint = clique numa miniatura para abrir a sessão
grid-empty = Nenhuma conexão com VNC na lista atual do catálogo.
grid-connecting = Conectando…
grid-ssh-error = SSH: { $error }
grid-reconnecting = Reconectando, tentativa { $attempt }…
grid-gave-up = Sem resposta: { $error }
grid-closed-error = Conexão encerrada: { $error }
grid-closed-by-server = Conexão encerrada pelo servidor
grid-error-with-vault = { $error } ({ $vault })
vnc-retry = Tentar de novo
vnc-retrying = Tentando de novo…
vnc-font-not-read = fonte { $path } não lida: { $error }

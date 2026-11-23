# vnc
grid-back = ← Back
grid-title = Grid
grid-connection-count = { $count ->
    [one] 1 VNC connection
   *[other] { $count } VNC connections
}
grid-quality = Quality: { $quality }
grid-click-hint = click a thumbnail to open the session
grid-empty = No VNC connections in the current catalog list.
grid-connecting = Connecting…
grid-ssh-error = SSH: { $error }
grid-reconnecting = Reconnecting, attempt { $attempt }…
grid-gave-up = No response: { $error }
grid-closed-error = Connection closed: { $error }
grid-closed-by-server = Connection closed by the server
grid-error-with-vault = { $error } ({ $vault })
vnc-retry = Try again
vnc-retrying = Trying again…
vnc-font-not-read = font { $path } not read: { $error }

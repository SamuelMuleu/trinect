# terminal
terminal-tab-title = Terminal { $number }
terminal-tab-closed = { $title } (closed)
terminal-close-tab = Close tab
terminal-new-tab = New tab on the same connection
terminal-log = log
terminal-log-recording = Recording to { $path }
terminal-log-hint = Record this tab's output to a text file
terminal-search = search
terminal-search-shortcut = Ctrl+Shift+F
terminal-no-tabs = No tabs open. Use + to open a terminal.
terminal-opening = Opening the terminal…
terminal-no-log-dir = no data folder for the log
terminal-log-not-created = log not created in { $dir }: { $error }
terminal-log-interrupted = log stopped: { $error }
terminal-log-header = # ShellView: { $name }, started { $stamp } UTC
terminal-not-opened = Terminal not opened: { $error }
terminal-connection-lost = Connection lost: { $error }
terminal-shell-exited-code = Shell exited (code { $code })
terminal-shell-exited = Shell exited
terminal-reason-and-error = { $reason }; { $error }
terminal-link-hint-url = Ctrl+click opens in the browser
terminal-link-hint-host = Ctrl+click offers a quick connection to { $host }
terminal-search-hint = Search history
terminal-search-previous = Previous (Enter)
terminal-search-next = Next (Shift+Enter)
terminal-search-close = Close search (Esc)
terminal-search-not-found = no matches
terminal-quick-connect = Quick connect to { $host } (new window)
terminal-copy = Copy
terminal-more-tabs = { $count ->
    [one] 1 more terminal
   *[other] { $count } more terminals
}

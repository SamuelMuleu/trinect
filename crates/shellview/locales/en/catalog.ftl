# catalog

## Start screen (catalog_view.rs)
catalog-search-hint = Search name, host or #tag, or connect to user@host
catalog-search-tooltip = Space-separated terms must all match; #pdv looks only at tags. user@host, host or host:port offers to connect without saving.
catalog-clear-search = Clear the search
catalog-settings = Settings
catalog-more = Import and export
catalog-import = Import catalog…
catalog-export = Export catalog…
catalog-view = Grid with the last screen of each connection, or compact list
catalog-view-grid = Grid
catalog-view-list = List
catalog-tile-open = Open
catalog-tile-go-to-tab = Go to tab
catalog-tile-no-snapshot = No screen kept
catalog-tile-no-snapshot-note = The screen is kept when the session closes
catalog-tile-no-snapshot-short = no screen kept
catalog-tile-no-screen = terminal and files, no screen
catalog-tile-not-now = { $when }, not the screen now
catalog-tile-snapshot-hint = The grid shows the last screen kept, not the screen now
catalog-snapshot-today = screen from today { $time }
catalog-snapshot-yesterday = screen from yesterday { $time }
catalog-snapshot-day = screen from { $day } { $time }
catalog-new-connection = New connection
catalog-new-hint = New connection ({ $key })
catalog-all-connections = All connections
catalog-favorites = Favorites
catalog-recent = Recent
catalog-ungrouped = No group
catalog-ungrouped-hint = Connections outside any group
catalog-groups = Groups
catalog-no-groups = No groups yet.
catalog-rail-hint = Collapse the sidebar (Ctrl+B)
catalog-rail-open-hint = Open the sidebar (Ctrl+B)
catalog-count = { $count ->
    [one] 1 connection
   *[other] { $count } connections
}
catalog-shown-of-total = { $shown } of { $total }
catalog-connect-to = Connect to { $address } without saving
catalog-connect-to-note = nothing here is saved · Enter
catalog-quick-no-match = No catalog connection matches “{ $query }”.
catalog-nothing-found = No connection with “{ $query }”
catalog-nothing-found-hint = The search looks at name, host, group and tags. Several terms must all match; #tag looks only at tags.
catalog-empty-title = No connections here
catalog-empty-first = Add the first machine or import an exported catalog.
catalog-empty-favorites = Star a connection to see it here.
catalog-empty-recent = Connections you open show up here.
catalog-empty-group = This group is empty. Add a connection to it or drag one here.
catalog-pick-all = Select every visible one (Ctrl+A)
catalog-sort-by = Sort by { $column }
catalog-column-name = Name
catalog-column-host = Host
catalog-column-group = Group
catalog-column-state = State
catalog-column-tags = Tags
catalog-column-services = Services
catalog-column-last-used = Last used
catalog-state-connected = connected
catalog-state-connecting = connecting
catalog-state-failed = did not connect
catalog-service-off = no { $service }
catalog-last-now = now
catalog-last-minutes = { $count } min ago
catalog-last-hours = { $count } h ago
catalog-last-days = { $count ->
    [one] yesterday
   *[other] { $count } days ago
}
catalog-picked = { $count } selected
catalog-open-many = Open { $count }
catalog-delete-many = Delete { $count }…
catalog-clear-picked = Clear the selection (Esc)
catalog-favorite = Add to favorites
catalog-unfavorite = Remove from favorites
catalog-rename = Rename
catalog-rename-f2 = Rename ({ $key })
catalog-group-color = Group color
catalog-group-color-reset = Use the theme color
catalog-hint = ↑↓ choose · Enter opens · { $edit } renames · { $search } searches or connects
catalog-hint-search = Enter opens · Esc clears the search
catalog-status-picked = { $count } selected
catalog-status-found = { $shown } of { $total } with “{ $query }”
catalog-status-one = { $name } · { $host } · last opened { $last }
catalog-last-never = never opened
catalog-hint-many = Enter opens all · Del deletes · Esc clears the selection
catalog-hint-quick = Enter connects without saving · Esc clears the search
catalog-new-folder = New group
catalog-new-folder-in = New group in { $parent }
catalog-new-subfolder = New subgroup
catalog-delete-folder = Delete group
catalog-delete-folder-disabled = Move or delete the group's connections first
catalog-open = Open
catalog-edit = Edit…
catalog-duplicate = Duplicate
catalog-move-to-folder = Move to
catalog-delete = Delete…
catalog-root = No group
catalog-wordmark = shellview

## Validation (catalog.rs)
catalog-missing-host = enter a host
catalog-missing-service = select at least one service
catalog-missing-ssh-user = enter the SSH user
catalog-invalid-port = invalid { $service } port: { $text }

## Connection editor (connection_form.rs)
catalog-form-new = New connection
catalog-form-edit = Edit connection
catalog-form-save = Save
catalog-form-cancel = Cancel
catalog-form-saved-hint = leave blank to keep the saved one
catalog-form-name = Name
catalog-form-host = Host
catalog-form-host-hint = 192.0.2.10 or pos301.store
catalog-form-tags = Tags
catalog-form-tags-hint = comma separated
catalog-form-port = Port
catalog-form-password = Password
catalog-form-tunnel-disabled = Select SSH or SFTP to carry VNC through the tunnel
catalog-form-user = User
catalog-form-key-file = Private key
catalog-form-key-file-hint = optional; the agent is tried first
catalog-form-passphrase = Passphrase
catalog-form-forget = delete

## Quick connect and command line (form.rs)
form-usage = usage: shellview [--ssh USER] [--ssh-port PORT] [--ssh-key FILE] [ADDRESS]
form-missing-value = { $option } needs a value
form-unknown-option = unknown option: { $arg }
form-extra-argument = extra argument: { $arg }
form-vnc-address = VNC address
form-vnc-address-hint = host, host:1 or host::5900
form-vnc-password = VNC password
form-ssh-tunnel = SSH tunnel
form-ssh-user = SSH user
form-ssh-port = SSH port
form-ssh-password = SSH password

## VNC address (address.rs)
address-missing = enter an address
address-unclosed-bracket = IPv6 bracket not closed
address-empty-host = empty host
address-invalid-port = invalid port: { $port }
address-invalid-display = invalid display: { $display }
address-invalid = invalid address: { $input }

## Vault (vault.rs)
vault-error = system vault: { $error }

## Connection editor in sections
editor-pane-general = General
editor-pane-ssh = SSH and SFTP
editor-name-hint = Left empty, the host is used
editor-group = Group
editor-no-group = (no group)
editor-notes = Notes
editor-notes-hint = E.g.: scale on ttyS1; restart only off peak
editor-services = Services of this machine
editor-service-sftp = files
editor-service-vnc = screen
editor-service-ssh = terminal
editor-services-note = Each checked service becomes a session column and a section on the left. SFTP and the terminal share one SSH connection. Passwords stay in the system vault, never in the catalog.
editor-ssh-off = Check SSH or SFTP in General to use these fields.
editor-vnc-off = Check VNC in General to use these fields.
editor-auth = Authentication
editor-auth-key = Key
editor-auth-agent = SSH agent
editor-key-file = Key file
editor-key-passphrase = Key passphrase
editor-passphrase-hint = leave blank if the key has no passphrase
editor-agent-note = Uses the keys loaded in the system SSH agent (SSH_AUTH_SOCK). No password or key is stored in shellview.
editor-tunnel = Tunnel
editor-tunnel-check = Carry the screen over SSH (recommended)
editor-tunnel-hint = The screen travels encrypted in the SSH connection; the VNC port need not be open on the network.
editor-missing-host = Enter the IP or the machine name.
editor-missing-key = Enter the key file.
editor-invalid-port = Invalid port: use 1 to 65535.
editor-unsaved = There are unsaved changes.
editor-discard = Discard
editor-keep-editing = Keep editing
editor-test = Test connection
editor-save-connect = Save and connect
editor-close = Close (Esc)
editor-test-missing-host = Enter the IP or the machine name to test.
editor-test-testing = testing…
editor-test-answered = answered ({ $server })
editor-test-tunnel = through the tunnel: tested on connect
editor-test-closed = port closed
editor-test-timeout = no answer in { $seconds } s
editor-test-silent = connected, but no greeting
editor-test-no-host = host not found
editor-test-not-service = answered, but it is not { $service }
editor-key-file-hint = ~/.ssh/id_ed25519

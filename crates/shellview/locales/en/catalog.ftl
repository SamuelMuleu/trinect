# catalog

## Start screen (catalog_view.rs)
catalog-search-hint = Search by name, host, folder or tag
catalog-clear-search = Clear search
catalog-settings = ⚙ Settings
catalog-file-menu = File
catalog-import = Import catalog…
catalog-export = Export catalog…
catalog-grid = Grid
catalog-grid-hint = Live thumbnails of the VNC connections listed
catalog-quick-connect = Quick connect
catalog-new-connection = + New connection
catalog-all-connections = All connections
catalog-all-connections-count = All connections  ({ $count })
catalog-folder-row = ▸ { $name }  ({ $count })
catalog-shown-of-total = { $shown } of { $total }
catalog-empty = No connections yet. Create the first one with “+ New connection”.
catalog-nothing-found = Nothing found.
catalog-new-folder = New folder
catalog-new-folder-in = New folder in { $parent }
catalog-new-subfolder = New subfolder
catalog-delete-folder = Delete folder
catalog-delete-folder-disabled = Move or delete the folder's connections first
catalog-add-folder = + Folder
catalog-open = Open
catalog-edit = Edit…
catalog-duplicate = Duplicate
catalog-move-to-folder = Move to folder
catalog-delete = Delete…
catalog-root = (root)

## Validation (catalog.rs)
catalog-missing-name = enter a name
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
catalog-form-name-hint = POS 301
catalog-form-host = Host
catalog-form-host-hint = 192.0.2.10 or pos301.store
catalog-form-folder = Folder
catalog-form-folder-hint = Store 117 or Stores/Store 117
catalog-form-tags = Tags
catalog-form-tags-hint = comma separated
catalog-form-services = Services
catalog-form-port = Port
catalog-form-password = Password
catalog-form-tunnel = Through the SSH tunnel
catalog-form-tunnel-disabled = Select SSH or SFTP to carry VNC through the tunnel
catalog-form-ssh-section = SSH (terminal and SFTP share the connection)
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

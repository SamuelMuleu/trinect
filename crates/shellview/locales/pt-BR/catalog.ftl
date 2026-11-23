# catalog

## Tela inicial (catalog_view.rs)
catalog-search-hint = Buscar por nome, host, pasta ou tag
catalog-clear-search = Limpar a busca
catalog-settings = ⚙ Configurações
catalog-file-menu = Arquivo
catalog-import = Importar catálogo…
catalog-export = Exportar catálogo…
catalog-grid = Grade
catalog-grid-hint = Miniaturas ao vivo das conexões VNC listadas
catalog-quick-connect = Conexão rápida
catalog-new-connection = + Nova conexão
catalog-all-connections = Todas as conexões
catalog-all-connections-count = Todas as conexões  ({ $count })
catalog-folder-row = ▸ { $name }  ({ $count })
catalog-shown-of-total = { $shown } de { $total }
catalog-empty = Nenhuma conexão ainda. Crie a primeira com “+ Nova conexão”.
catalog-nothing-found = Nada encontrado.
catalog-new-folder = Nova pasta
catalog-new-folder-in = Nova pasta em { $parent }
catalog-new-subfolder = Nova subpasta
catalog-delete-folder = Excluir pasta
catalog-delete-folder-disabled = Mova ou exclua as conexões da pasta antes
catalog-add-folder = + Pasta
catalog-open = Abrir
catalog-edit = Editar…
catalog-duplicate = Duplicar
catalog-move-to-folder = Mover para pasta
catalog-delete = Excluir…
catalog-root = (raiz)

## Validação (catalog.rs)
catalog-missing-name = informe o nome
catalog-missing-host = informe o host
catalog-missing-service = marque ao menos um serviço
catalog-missing-ssh-user = informe o usuário SSH
catalog-invalid-port = porta { $service } inválida: { $text }

## Editor de conexão (connection_form.rs)
catalog-form-new = Nova conexão
catalog-form-edit = Editar conexão
catalog-form-save = Salvar
catalog-form-cancel = Cancelar
catalog-form-saved-hint = em branco mantém a do cofre
catalog-form-name = Nome
catalog-form-name-hint = PDV 301
catalog-form-host = Host
catalog-form-host-hint = 192.0.2.10 ou pdv301.loja
catalog-form-folder = Pasta
catalog-form-folder-hint = Loja 117 ou Lojas/Loja 117
catalog-form-tags = Tags
catalog-form-tags-hint = separadas por vírgula
catalog-form-services = Serviços
catalog-form-port = Porta
catalog-form-password = Senha
catalog-form-tunnel = Pelo túnel SSH
catalog-form-tunnel-disabled = Marque SSH ou SFTP para levar o VNC pelo túnel
catalog-form-ssh-section = SSH (terminal e SFTP usam a mesma conexão)
catalog-form-user = Usuário
catalog-form-key-file = Chave privada
catalog-form-key-file-hint = opcional; o agent é tentado antes
catalog-form-passphrase = Frase-senha
catalog-form-forget = apagar

## Conexão rápida e linha de comando (form.rs)
form-usage = uso: shellview [--ssh USUÁRIO] [--ssh-port PORTA] [--ssh-key ARQUIVO] [ENDEREÇO]
form-missing-value = { $option } pede um valor
form-unknown-option = opção desconhecida: { $arg }
form-extra-argument = argumento a mais: { $arg }
form-vnc-address = Endereço VNC
form-vnc-address-hint = host, host:1 ou host::5900
form-vnc-password = Senha VNC
form-ssh-tunnel = Túnel SSH
form-ssh-user = Usuário SSH
form-ssh-port = Porta SSH
form-ssh-password = Senha SSH

## Endereço VNC (address.rs)
address-missing = informe o endereço
address-unclosed-bracket = colchete do IPv6 não fechado
address-empty-host = host vazio
address-invalid-port = porta inválida: { $port }
address-invalid-display = display inválido: { $display }
address-invalid = endereço inválido: { $input }

## Cofre (vault.rs)
vault-error = cofre do sistema: { $error }

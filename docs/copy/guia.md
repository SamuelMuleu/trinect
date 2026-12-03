# Guia de copy

Regras para os textos da interface (`crates/shellview/locales/*/*.ftl`) e do README. Valem para pt-BR, o idioma de referência, e para o inglês, que traduz o sentido e não a frase.

## Tom de voz

- Quem lê é técnico de suporte ou administrador de rede, no meio de um atendimento. O texto diz o que aconteceu e o que fazer, nessa ordem.
- Impessoal: "Parou após 5 tentativas", nunca "Parei". O app não fala de si na primeira pessoa e não agradece.
- Segunda pessoa só quando a ação é de quem usa: "Você mudou esta conexão e alguém da equipe também".
- Fato concreto em vez de adjetivo: porta, host, segundos, número de itens.
- Sem emoji, ponto de exclamação, vocabulário de propaganda ou "não é X, é Y".
- O nome do app nunca é escrito à mão: os textos usam o termo `{ -app-name }`, definido em `app.ftl`, e o nome aparece em minúsculas. Prefira frases que não precisem do nome ("Nenhuma senha fica guardada aqui").

## Glossário

| pt-BR | en | Significado | Evitar |
|---|---|---|---|
| conexão | connection | Cadastro de uma máquina no catálogo: host, serviços, credencial. | máquina (quando é o cadastro), host (quando é o cadastro) |
| máquina | machine | O computador remoto em si. | servidor, quando não é o lado servidor de um protocolo |
| host | host | Endereço (IP ou nome) de uma conexão. | IP, quando também aceita nome |
| catálogo | catalog | A lista de conexões e grupos. | lista, cadastro |
| grupo, subgrupo | group, subgroup | Pasta do catálogo. "Pasta" fica só para diretório de arquivo. | pasta (no catálogo) |
| catálogo da equipe | team catalog | Catálogo compartilhado por arquivo TOML ou repositório git. | catálogo compartilhado |
| sessão | session | Uma conexão aberta numa aba, com suas colunas. | conexão (quando é a aba aberta) |
| coluna | column | SFTP, VNC ou SSH dentro da sessão. | painel |
| tela | screen | A imagem do VNC. "Tela" também é a área do app; prefira "tela remota" quando houver dúvida. | display, desktop |
| terminal | terminal | A coluna SSH. | console, shell (shell só para o processo remoto) |
| arquivos | files | A coluna SFTP. | explorador |
| mural | wall | Várias telas VNC ao vivo, só para olhar. | grade (Grade é a vista do catálogo com a última imagem guardada) |
| Grade, Lista | Grid, List | As duas vistas do catálogo. | mosaico |
| imagem guardada | saved picture | Última tela de uma conexão, gravada ao fechar a sessão. | miniatura ao vivo |
| conexão rápida | quick connection | Conexão aberta sem cadastro. | conexão temporária |
| salto | jump | Jump host: na primeira ocorrência de uma tela, "Salto (jump host)"; depois, "salto". | bastião, via |
| túnel | tunnel | O VNC dentro da conexão SSH. | encaminhamento (que é outra coisa) |
| encaminhamento | forward | Porta local (-L) ou remota (-R) pela conexão SSH. | túnel, redirecionamento |
| credencial | credential | Usuário com senha, chave ou agente SSH. "Credenciais padrão" do grupo. | login (como substantivo para a credencial) |
| login | login | O ato de entrar: "o login foi recusado". | logon, autenticação (para o ato) |
| cofre do sistema | system vault | Secret Service no Linux, Credential Manager no Windows. | keyring, chaveiro |
| agente SSH | SSH agent | ssh-agent e equivalentes (SSH_AUTH_SOCK). | agent, ssh-agent (na interface) |
| senha da chave | key passphrase | Senha que protege a chave privada. | frase-senha |
| chave de host | host key | Chave pública do servidor SSH ou RSA-AES. Gravada em `known_hosts`. | fingerprint (é a impressão digital, não a chave) |
| impressão digital | fingerprint | Resumo SHA-256 da chave de host. | hash |
| no ar, fora do ar | up, down | Resultado da verificação de portas. | ligado, desligado (são para opções) |
| verificar | check | Testar as portas das conexões. | pingar, testar (testar fica para o botão do editor) |
| Só ver | View only | VNC sem enviar mouse e teclado. | somente leitura (fica para catálogo da equipe) |
| somente leitura | read-only | Catálogo da equipe que não aceita mudança daqui. | |
| capturar, liberar o teclado | capture, release the keyboard | Teclado indo para a tela remota. | prender, soltar |
| excluir | delete | Apagar de vez (com Desfazer quando existe). | apagar, deletar |
| remover | remove | Tirar um registro sem apagar a origem: chave de host, catálogo da equipe, credenciais padrão. | |
| tirar | take off | Tirar de uma lista na tela: termo da busca, item da fila, tela do mural. | |
| enviar, baixar | upload, download | Direção da transferência SFTP. | subir, upload |

## Regras por tipo de texto

### Erro

- Duas formas, conforme onde aparece:
  - Mensagem inteira (aviso, faixa, janela): frase com inicial maiúscula e ponto. Primeiro o que falhou, depois a causa, depois o que fazer. "A tela de estacao-01 não abriu (tempo esgotado). Terminal e arquivos seguem disponíveis."
  - Trecho que entra em outra frase (`{ $error }`, `{ $reason }`): minúscula, sem ponto final. "porta VNC inválida: 99999".
- O que fazer aponta o lugar exato: "no editor da conexão, seção VNC", "em Configurações > Conexão".
- Não culpe quem usa e não especule. Quando há mais de uma causa provável, liste: "causas comuns: o nome já existe ou a pasta não está vazia".
- Nunca diga "sem cifra" ou "seguro" sem conferir o caso: com VeNCrypt X509 ou RSA-AES o VNC direto também é cifrado.

### Confirmação

- O título é a ação com o objeto: "Excluir 3 conexões", "Desconectar estacao-01?".
- O corpo diz a consequência e se dá para desfazer: "Dá para desfazer logo depois, pelo aviso ou com Ctrl+Z" ou "O servidor não tem lixeira: não dá para desfazer."
- O botão de confirmar repete o verbo do título com a quantidade ("Excluir 3", "Executar em 12 máquinas"). Nunca "OK" ou "Sim".
- O botão de recusar diz o que mantém quando "Cancelar" for ambíguo: "Continuar conectado", "Manter a do servidor".
- Ação sem volta e em muitas máquinas pede digitação (o número de máquinas, o host); o texto diz o porquê.

### Botão e item de menu

- Verbo no infinitivo com o objeto quando o contexto não basta: "Salvar e conectar", "Copiar detalhes".
- Só a primeira letra maiúscula. Reticências (…) quando abre uma janela que pede mais dados antes de agir.
- Até 3 palavras no botão; quantidade no fim ("Abrir 4").

### Dica (tooltip)

- Repete ou completa o rótulo e o atalho: "Nova conexão (Ctrl+N)".
- Não guarda informação necessária: o que explica risco, estado ou por que um controle está desligado vai em texto visível.
- Sem ponto final quando é um fragmento.

### Estado vazio

- Primeira linha: o que não há ("Nenhuma conexão aqui"). Segunda: como fazer aparecer, com o controle nomeado ("Marque a estrela de uma conexão para ela aparecer aqui").
- Filtro ou busca sem resultado diz qual filtro: "Nenhuma conexão com “301”".

### Aviso de resultado

- Fato no passado com o objeto: "3 conexões movidas para Filial Norte." Ação de desfazer no próprio aviso.
- Contagens: toda mensagem com número usa seletor de plural, com `[0]` explícito quando zero é possível (em pt-BR a regra `[one]` também pega o zero).

### Formatação

- Aspas curvas “ ” nos dois idiomas, para nomes de botão citados e termos buscados.
- Unidades com espaço: "5 s", "360 px", "60 MB". Hora "às 14:05".
- Atalhos como o teclado escreve: Ctrl+Shift+F, Enter, Esc.
- Exemplos usam endereços de documentação (192.0.2.0/24, 198.51.100.0/24, exemplo.lan) e nomes genéricos (estacao-01, srv-arquivos). Nada de cliente, loja ou IP real.

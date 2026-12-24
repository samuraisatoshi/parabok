# Recursos

Uma pessoa que nunca viu o Parabok precisa de uma frase antes destes nomes. O Parabok guarda as tentativas que não devem virar commit. Cada tentativa é a ideia, os arquivos e os números. As tentativas que ninguém superou em todos os números ainda competem. `promote --dest` materializa os arquivos aprovados numa pasta; `--git` também cria um commit numa worktree Git existente. Os nomes abaixo são os que os comandos e o JSON usam.

## O que uma hipótese é

O identificador é o hash BLAKE3 dos bytes canônicos: árvore, pais, aresta, premissa, causas, revisão, intenção e agente. O nome da campanha, a data, as medições e o gasto de tokens não entram no hash. A mesma hipótese é o mesmo nó.

Arestas:

- `seed` — a única origem.
- `mutate` — os arquivos mudaram e a crença permanece. É a aresta padrão do `record`.
- `revert` — o passo volta a uma hipótese anterior.
- `revise_premise` — a própria crença mudou.
- `synthesize` — dois ou mais pais.

Status, nos valores JSON:

- `on_frontier` — medida, e nenhuma outra hipótese a supera.
- `superseded` — medida, e outra da fronteira é melhor.
- `rejected` — alguém gravou o motivo.
- `unmeasured` — ainda não há ensaio completo para o esquema da campanha.

Sair da fronteira não grava rejeição. Se não há motivo, a leitura diz que o motivo não foi gravado (para `superseded`, também nomeia quem ganhou e a métrica; para `unmeasured`, não há vencedor). Em pt-BR essa frase é `Motivo não gravado.`

O texto que a pessoa vê segue o idioma do computador (`LC_ALL`, depois `LC_MESSAGES`, depois `LANG`). Os quatro valores JSON acima não mudam. Agente lê o campo `status`, não a frase traduzida.

## Onde os arquivos ficam

O store é `.parabok/` no diretório de `--repo`: log append-only, pack e SQLite. Na pasta semeada ficam `.parabok-workspace` e `.parabok-index`.

Mantenha `.parabok/` em disco local. Um store em pasta de rede, ou em Dropbox, OneDrive, iCloud Drive ou pasta sincronizada parecida, faz todo comando sob `--format json` acrescentar um item em `warnings` com `code` `shared_folder` (resultado em lista mantém o formato e o aviso vai para stderr; `--format text` imprime o aviso em stdout). Processos na mesma máquina tomam uma trava de arquivo no log de objetos e esperam um tempo limitado, depois falham com `store_busy`.

A varredura não lê `.gitignore`. Pula `.git`, `.parabok`, `target`, `node_modules`, `.build` e `DerivedData`. Um `.parabokignore` na raiz da pasta semeada lista prefixos relativos; esse arquivo, `.parabok-workspace` e `.parabok-index` não entram no hash. Symlink na varredura é erro. Evite hardlinks entre árvores (a varredura não os detecta).

## Comandos

`--repo` aponta o store. `--format` é `json` (padrão) ou `text`.

Leitura, antes de agir:

- `context` — mapa da campanha: problema, causas, agentes, interações, tokens, idade e ramificações. `--view summary` é a primeira leitura: fronteira, becos sem saída, o que falta medir, ids curtos. `--view tree` é uma tabela com todas as hipóteses. `--view full` é o mapa inteiro e é grande (na CLI o padrão é `full`; no MCP `context` o padrão é `summary`). Uma tabela traz `cols` uma vez e um array por linha; `n` é o tamanho real e `omitted` as linhas cortadas (`--limit`, `--depth` na tree, `--ids full` para ids de 64 hex).
- `guide` — comandos mais o mapa do repositório aberto.
- `capabilities` — metadados legíveis por máquina do binário (versão, schema, transportes MCP, ferramentas, recursos, prompts, harnesses e recursos ativos).
- `doctor` — verificação somente leitura da integridade do repositório (SQLite/WAL, `objects.log`, trava e pasta compartilhada).
- `export` — snapshot determinístico em JSON ou TSV (`--layout tsv`) de fronteira, rejeições, promoções e gastos com tags `--ref` (`--campaign`, `--include`, `--since`, `--ref`).
- `frontier` — o que ainda compete.
- `why` — uma hipótese: causa, medição, quem a superou, pais e filhos. Aceita vários ids e lista as promoções de cada um.
- `recall` — busca pela premissa via SQLite FTS5 (`unicode61`). Devolve status e pai. Acentos latinos são normalizados; tonos grego é comparado literalmente.
- `compare` — duas hipóteses medidas: quem fica e quais arquivos mudaram.
- `file-diff` — o texto de um caminho entre duas hipóteses.
- `status` — a pasta de trabalho contra a hipótese materializada.
- `backtrack` — volta para um pai.

Escrita:

- `init` — cria o store.
- `campaign create NOME --metric nome:higher|lower` — o esquema. Pode haver mais de uma métrica.
- `seed` — a primeira hipótese da campanha. A segunda origem é recusada. O caminho seguinte é `record`.
- `record` — a pasta mudou. Sem `--parent`, o pai é a hipótese do workspace, e o workspace passa a apontar para a hipótese nova. Aresta padrão: `mutate` (`synthesize` exige dois ou mais `--parent`; `revise_premise` aceita `--revises`, usando o primeiro pai por padrão). Toda escrita (`record`, `score`, `reject`) responde com `status` e com `next`: um array JSON com o próximo passo (vazio quando não há), por exemplo `[{"do":"score","variant":ID,"metrics":[...]}]` ou `[{"do":"record","parent":ID}]`. O `score` diz também `entered` (a fronteira agora tem esta hipótese) e `beat` (os ids que ele tirou da fronteira). Siga o `next` em vez de reler a campanha; um `score` repetido não informa mudança.
- `score --key CHAVE --metric nome=número` — acrescenta um ensaio na mesma variante. O identificador não muda. Não apaga os anteriores. `--key` é obrigatório sem `--from-trace` (1 a 128 caracteres de `A-Za-z0-9._:-`). A mesma chave com os mesmos números responde `duplicate: true` e não grava nada. A mesma chave com outros números falha com `idempotency_conflict`. `score --from-trace ARQUIVO` (ou `-` para stdin) lê um arquivo `tlcrs.trace.v1` escrito por `tlc-rs --tlcrs-trace-json=ARQUIVO` e deriva `violations` (0 ou 1), `proof` (0 ou 1), `dead_actions` e `states`; guarda as que a campanha declara e pode ser combinado com `--metric` para as demais. Sem `--key`, a chave é `tlc:` mais um hash do veredito, então ler o mesmo resultado duas vezes dá `duplicate`. Uma execução que não decidiu a afirmação (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) é recusada com `context.field`. O Parabok nunca executa o tlc-rs.
- `reject --reason "..."` — ato explícito. O motivo fica no grafo.
- `spend --tokens N` — livro à parte. Não entra no hash, não é métrica e não trava o `record`. Zero tokens é recusado.
- `materialize` — copia a hipótese para uma pasta.
- `promote` — `--dest` materializa a variante vencedora numa pasta; `--git` exige uma worktree Git e cria um commit. Nenhum modo faz merge nem remove do destino caminhos ausentes da variante. Só uma variante na fronteira é promovida; qualquer outra recebe `not_on_frontier`, com o status e os ids da fronteira. `--force --reason <texto>` é um override humano que a política em `PARABOK_FORCE_PROMOTE` (`deny` por padrão, `tty`, `allow`) pode recusar com `force_denied`; o `promote` do MCP não tem force. Repetir um promote para o mesmo destino devolve `already_promoted`.
- `pack` — compacta blobs frios. Não muda a leitura de status nem de record.

Visores, todos chamam o executável:

- `web` — página em `127.0.0.1:9420`.
- `tui` — terminal.
- `mcp` — servidor MCP em stdio por padrão, ou Streamable HTTP via `--http <bind>` (`POST /mcp`, `GET /mcp` SSE, `DELETE /mcp`, `GET /healthz`, `--bearer-env` e `--allow-remote` opcionais). Ferramentas executam in-process. `tui`, `web`, `serve`, `obsidian`, `mcp` e `setup` não são listados e recusam. Todo schema de entrada é fechado: campo desconhecido, tipo errado ou valor fora das opções falha com `invalid_arguments` e `context.field`, nunca com texto de linha de comando. O resultado vem como texto e `structuredContent` (array vira `{"items": [...]}`); ferramentas de leitura publicam `outputSchema`. O prompt `research_loop` (`prompts/list`, `prompts/get`, argumentos opcionais `campaign` e `repo`) inicia o ciclo. O recurso `parabok://campaign/<nome>/frontier` (ou `?repo=<urlencoded>`) expõe a fronteira com suporte multi-workspace via MCP `roots/list` e `PARABOK_REPO`; `resources/subscribe` envia `notifications/resources/updated` em até 2 segundos (`resources/unsubscribe` interrompe). O contrato fica em `parabok://contract` e `parabok://contract/{part}`.
- `setup <runner>` — escreve a configuração MCP para `claude-code` (`.mcp.json`), `opencode` (`opencode.json`), `antigravity` (`.agents/plugins/parabok/mcp_config.json`), `cursor` (`.cursor/mcp.json`), `grok` (`.grok/mcp.json`), `codex` (bloco gerenciado em `.codex/config.toml`) ou `all`, com `--transport stdio|http` e `--url`. Em modo `stdio`, valida o comando (`--command`, padrão `parabok`) antes de gravar. Outras entradas ficam intactas; `--dry-run` não grava nada. Uma pessoa o executa; não é uma ferramenta MCP.
- `obsidian` — instala o visor no vault. O comando no Obsidian é Open Parabok.

Remoto: `serve`, `push`, `fetch`. O remoto não faz checkout nem merge. Não reenvia objeto que o outro lado já tem.

## Fronteira

Entram todas as medições completas que ninguém supera. Duas medições incomparáveis da mesma hipótese ficam as duas. Uma medição estritamente pior sai da fronteira e permanece no histórico. Não se mistura métrica de um ensaio com métrica de outro. Hipótese rejeitada fica fora. Duas hipóteses incomparáveis continuam as duas. Não se funde a campanha para forçar um vencedor.

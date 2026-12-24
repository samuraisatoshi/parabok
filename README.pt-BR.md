<p align="center">
  <img src="docs/assets/parabok-banner.svg" alt="Parabok — Grafo de Hipóteses e Fronteira de Pareto Fora do Git" width="760" />
</p>

**Parabok** (tupi antigo *parabok*, verbo transitivo: "escolher, separar o bom do ruim") mantém fora do Git as tentativas que falharam durante o trabalho de um agente.

# Parabok

[English](README.md) · [Português](README.pt-BR.md)

O Parabok (Agent Code Variant Control) é o lugar em que um agente de código guarda as tentativas que não devem virar commit.

Um agente testa muitas versões da mesma mudança. Colocar cada tentativa que falhou no Git enche o repositório, e o agente seguinte se perde nesse histórico. O Parabok registra cada tentativa como uma hipótese: a ideia, os arquivos e a medição. Você vê quais tentativas ainda competem. O Git recebe uma árvore, a que você aprova.

`parabok promote --dest` materializa essa árvore aprovada numa pasta. `--git` exige uma worktree Git, materializa e adiciona os arquivos e cria um commit. As outras tentativas ficam em `.parabok`. Nenhum modo faz merge, limpa o destino ou remove caminhos ausentes da hipótese.

Uma pessoa usa o mesmo registro. Pesquisadores, desenvolvedores e engenheiros de software comparam abordagens com os mesmos comandos. A leitura é `--format text`, `parabok tui` ou `parabok web`. Um agente chama a CLI ou o servidor MCP `parabok mcp`.

A descrição mais longa do desenho está em [PAPER.md](PAPER.md) ([português](PAPER.pt-BR.md)). Essa nota é uma descrição do sistema. Não é um artigo com revisão por pares e não relata um estudo com usuários.

A regra de quais tentativas ainda competem foi conferida com o TLC. O modelo, a execução e os gráficos estão em [TLA.md](TLA.md) ([português](TLA.pt-BR.md)). Os módulos estão em [specs/frontier](specs/frontier).

## As palavras, uma vez

- Uma **tentativa** é uma versão dos arquivos, mais a frase que diz o que você acredita. Os comandos chamam isso de hipótese.
- Uma **campanha** é uma pergunta, e os números com que você vai comparar as tentativas.
- Uma **medição** são esses números escritos para uma tentativa. Os comandos chamam isso de ensaio, ou de score.
- A **fronteira** são as tentativas que ninguém superou em todos os números. Duas tentativas podem continuar as duas.
- **Promote** materializa a tentativa aprovada com `--dest`; `--git` também cria um commit numa worktree Git existente. As outras ficam fora do Git.

## Instalar

Com Homebrew no macOS ou no Linux:

```bash
brew tap samuraisatoshi/tap
brew install samuraisatoshi/tap/parabok
```

A fórmula instala o binário verificado da release estável mais nova. Release candidates nunca chegam ao tap.

Com Scoop no Windows:

```powershell
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok
```

O manifesto instala o zip verificado do Windows da release estável mais nova, e `scoop update parabok` acompanha as próximas releases. Release candidates nunca chegam ao bucket.

Ou gere o binário `parabok` a partir deste repositório:

```bash
cargo build --release -p parabok-cli
install -m 755 target/release/parabok ~/.local/bin/parabok
```

Os arquivos de release, quando publicados, são Linux x86_64, Linux arm64, macOS Apple Silicon e macOS x86_64 (`.tar.gz`), mais Windows x86_64 (`.zip`). Cada arquivo traz o binário e o `LICENSE`. O `SHA256SUMS` lista todos os arquivos; confira um download com `sha256sum -c SHA256SUMS`.

A saída padrão é JSON. Use `--format text` quando quiser frases. As frases seguem o idioma do computador (`LC_ALL`, depois `LC_MESSAGES`, depois `LANG`). O inglês é o recurso quando o idioma não é identificado. Estes quatro valores de status no JSON não dependem do idioma: `on_frontier`, `superseded`, `rejected`, `unmeasured`.

## Agents LLM

Uma pessoa lê esta página. Um agente que vai usar a ferramenta roda `parabok assistant` antes de explicar o Parabok ou chamar outro comando. A resposta volta no idioma do computador. Se você registra `parabok mcp`, essa mesma resposta é a ferramenta `assistant`.

A resposta tem oito partes: `indice`, `objetivo`, `recursos`, `como-usar`, `boas-praticas`, `exemplos`, `mau-uso`, `trade-offs`. Leia nessa ordem e pare quando a pergunta já tiver resposta.

### CLI

```bash
parabok assistant
parabok --format text assistant
parabok assistant --part como-usar
```

O padrão é JSON. `lang` é o idioma (`en-US` quando a língua falta ou é desconhecida). `documents` é o contrato: cada item tem `id`, `source`, `text` e `metadata`. `index` diz a um agent que também tem o MCP do Ukar para enviar esse array `documents` ao `rag.index` uma vez. A busca seguinte usa `rag.search`. `--part` devolve um documento. Uma parte desconhecida é erro (`unknown assistant document`).

O trabalho passa pelo mesmo binário. `seed`, `record`, `score`, `frontier`, `why`, `recall`, `compare`, `reject` e `promote` são os verbos. Não abra `.parabok/graph.sqlite`, o log nem o pack. No JSON, leia o campo `status`. Os quatro valores continuam `on_frontier`, `superseded`, `rejected` e `unmeasured`. A frase traduzida é para uma pessoa.

Mantenha `.parabok/` em disco local. Um store em pasta de rede, ou em Dropbox, OneDrive, iCloud Drive ou pasta sincronizada parecida, faz todo comando acrescentar um item em `warnings` com `code` `shared_folder`; resultado em lista mantém o formato e o aviso vai para stderr. Processos na mesma máquina tomam uma trava de arquivo no log de objetos e esperam um tempo limitado, depois falham com `store_busy`. O log de objetos da 0.1.2 é atualizado na primeira escrita e a 0.1.2 passa a recusar o store; não misture a 0.1.2 com binários novos no mesmo store.

Um agente lê a campanha com `parabok context --view summary` (a ferramenta `context` do MCP responde assim por padrão): a fronteira, os becos sem saída com o motivo, o que ainda falta medir e `next`. Custa menos de 3 KB com 30 hipóteses, onde o mapa completo custa 19 KB, e continua limitado conforme a campanha cresce. `--view tree` é uma tabela com todas as hipóteses, o pai e quem a superou; `--view full` é o mapa inteiro. Os ids são curtos (12 hex ou mais, sempre resolvíveis); `--ids full` dá 64 hex. Uma tabela declara `cols` uma vez e manda um array por linha; `n` é o tamanho real e `omitted` as linhas cortadas por `--limit`.

Toda escrita (`record`, `score`, `reject`) responde com `status` e com `next`: a única chamada que faz a campanha avançar, por exemplo `{"do":"score","variant":ID,"metrics":[...]}` ou `{"do":"record","parent":ID}`. O `score` diz também `entered` (a fronteira agora tem esta hipótese) e `beat` (os ids que ele tirou da fronteira). Siga o `next` em vez de reler a campanha; um `score` repetido não informa mudança.

`score --from-trace ARQUIVO` (ou `-` para stdin) lê um arquivo `tlcrs.trace.v1` escrito por `tlc-rs --tlcrs-trace-json=ARQUIVO` e deriva `violations` (0 ou 1), `proof` (0 ou 1), `dead_actions` e `states`; guarda as que a campanha declara e pode ser combinado com `--metric` para as demais. Sem `--key`, a chave é `tlc:` mais um hash do veredito, então ler o mesmo resultado duas vezes dá `duplicate`. Uma execução que não decidiu a afirmação (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) é recusada com `context.field`. O Parabok nunca executa o tlc-rs.

### MCP

`parabok mcp` fala MCP em stdio. Ele não abre o armazenamento. Cada ferramenta sobe o binário `parabok` de novo e devolve a saída desse processo.

```json
{
  "mcpServers": {
    "parabok": {
      "command": "parabok",
      "args": ["mcp"]
    }
  }
}
```

Chame a ferramenta `assistant` primeiro, com o argumento opcional `part`. As outras ferramentas são os verbos da CLI. Passe `repo` quando a campanha não está no diretório atual do servidor. `tui`, `web`, `serve`, `obsidian` e `mcp` são para uma pessoa: não são listados e recusam sob o MCP. Todo schema de entrada é fechado. Campo desconhecido, tipo errado, valor fora das opções ou argumento obrigatório ausente falha com `invalid_arguments` e `context.field`; o erro nunca traz texto do parser da linha de comando. O resultado vem como texto e como `structuredContent` (um array vira `{"items": [...]}`), as ferramentas de leitura publicam um `outputSchema` e toda ferramenta traz `readOnlyHint`, `destructiveHint`, `idempotentHint` e `openWorldHint`.

O servidor também oferece o prompt `research_loop` (`prompts/list`, `prompts/get`, argumento opcional `campaign`). Um runner pode listá-lo como comando pronto. O texto são os documentos `como-usar` e `boas-praticas` do `parabok assistant`, no idioma do computador, então não há segunda cópia para manter.

#### Ser avisado quando a fronteira muda

A fronteira de cada campanha é o recurso MCP `parabok://campaign/<nome>/frontier` (`resources/list`, `resources/read`). Ele usa o repositório achado a partir da pasta do servidor. Um agente que espera outros agentes chama `resources/subscribe` uma vez. O servidor então envia `notifications/resources/updated` até 2 segundos depois de uma mudança nessa fronteira, e não envia nada quando uma escrita deixa a fronteira como estava. O servidor olha a pasta do armazenamento duas vezes por segundo e só lê a fronteira de novo quando um arquivo mudou. O aviso é uma dica, não o dado: leia o recurso, ou chame `frontier`, para saber a verdade. `resources/unsubscribe` interrompe o aviso. O contrato operacional canônico também está exposto como os recursos MCP `parabok://contract` e `parabok://contract/<part>` (`resources/list`, `resources/templates/list`, `resources/read`).

#### Configurar um runner

`parabok setup claude-code`, `parabok setup opencode` e `parabok setup antigravity` escrevem a entrada no projeto (`.mcp.json`, `opencode.json`, `.agents/plugins/parabok/mcp_config.json` com `plugin.json`). Primeiro sobem o comando (`--command`, padrão `parabok` no `PATH`) e pedem as ferramentas e o prompt `research_loop`; só gravam se o servidor responder. As outras entradas e chaves ficam. Um arquivo que não é JSON puro (comentários, vírgula final) ou que aninha servidores do OpenCode em `mcp.servers` é recusado e não é tocado. `--dry-run` mostra o arquivo e não grava nada. As chaves saem em ordem alfabética. Uma pessoa executa o `setup`; ele não é uma ferramenta MCP. Uma página, uma TUI ou um editor que quer os dados chama esse executável. Não reimplementa o grafo.

## Uma campanha

Uma campanha é uma pergunta. Você nomeia os números antes da primeira tentativa. `lower` significa que o número menor é melhor. `higher` significa que o número maior é melhor.

```bash
parabok init
parabok --format text campaign create integral \
  --metric residual:lower \
  --metric evaluations:lower
```

O nome é um token: letras, dígitos e `_`.

`seed` guarda a primeira versão dos arquivos e a frase que diz o que você acredita. Uma campanha tem uma primeira versão. Depois de editar os arquivos, `record` guarda a versão seguinte e aponta para a que você editou.

`score` é você escrevendo os números. Preencha cada número que nomeou. Se falta um, essa medição não compete.

A fronteira é quem ainda compete. Uma tentativa fica quando nenhuma outra é melhor em todos os números. Duas podem ficar: uma mais precisa, a outra mais barata. Uma tentativa que perde em todos os números sai dessa lista. Sair não é uma decisão. Você faz `reject` só quando decidiu que a tentativa acabou, e escreve o motivo:

```bash
parabok --format text reject --variant <id> --reason "a série diverge no extremo"
```

Se uma tentativa saiu da lista e você não a rejeitou, a leitura diz quem venceu e que o motivo não foi escrito.

`promote --dest` materializa a tentativa aprovada numa pasta. `promote --git` faz o mesmo numa worktree Git existente, adiciona os arquivos e cria o commit do qual você estava afastando os experimentos. Nenhum modo remove do destino caminhos ausentes da hipótese. As outras tentativas ficam em `.parabok`.

```bash
parabok --format text promote --variant <id> --git <checkout>
```

`promote` recusa uma hipótese que não está na fronteira, nos dois modos. O erro `not_on_frontier` diz o status e lista até 20 ids da fronteira, e nada é escrito. Uma pessoa pode passar por cima com `--force --reason "<por quê>"`; o motivo é obrigatório e fica guardado junto com o status que foi superado (o `why` mostra). A variável de ambiente `PARABOK_FORCE_PROMOTE` é a política: `deny` (o padrão), `tty` (só com terminal no stdin) ou `allow`; um override recusado falha com `force_denied`. O `promote` do MCP não tem force. Promover a mesma hipótese para o mesmo destino de novo devolve `already_promoted` e não escreve nada; se uma execução parou no meio, o próximo `promote` a termina sem um segundo commit. O `why` aceita vários ids.

Pergunte com `frontier` (quem ainda compete), `why` (uma tentativa), `compare` (duas tentativas) e `recall` (achar uma tentativa pela frase que você escreveu). Não abra `.parabok/graph.sqlite`, o log nem o pack.

## Parabok e container-use

O [container-use](https://github.com/dagger/container-use) (Dagger) dá a um agente de código uma caixa isolada e um branch Git, para o experimento não mexer no seu checkout. O Parabok lembra as tentativas, os números e qual delas você aprovou para o Git. Um não substitui o outro. A escolha segue o que você precisa.

O container-use cria um environment: um container Dagger, uma worktree e um branch. Os comandos rodam nesse container. As mudanças de arquivo caem nesse branch. O histórico de operações e o estado do container ficam em Git notes. Você inspeciona com `container-use log`, `diff` e `checkout`, e aceita o trabalho com `merge` (fica com os commits do environment) ou `apply` (deixa o diff preparado e escreve o seu commit). Um environment que falhou pode ser apagado. Vários agentes podem trabalhar ao mesmo tempo porque cada um tem o próprio container e o próprio branch.

O Parabok começa com uma pergunta e uma primeira versão dos arquivos (`seed`): o que você acredita, o que está supondo, o que espera conseguir e os arquivos. As versões seguintes são `record`. A aresta diz que tipo de passo foi: `mutate` muda os arquivos, `revert` volta a uma ideia anterior, `revise_premise` muda a própria crença, `synthesize` junta duas ou mais tentativas. Aí você escreve os números. O Git recebe um commit só quando você executa `promote --git` para a tentativa aprovada.

### Comparação

| Pergunta | Parabok | container-use |
| --- | --- | --- |
| O que é uma tentativa? | Uma versão dos arquivos, a frase que diz o que você acredita, e como ela se liga à versão anterior | Um environment: um container mais um branch Git |
| Onde ficam as outras tentativas? | Em `.parabok`; só a aprovada é materializada com `--dest` ou gravada com `--git` | Em branches de environment, com commits e Git notes |
| O que o histórico responde? | Quais medições ainda competem, e o motivo que você escreveu quando decidiu que uma tentativa acabou | Quais comandos rodaram, e o diff daquele branch |
| Como se descarta? | `reject` com um motivo, ou a tentativa fica fora da lista do que ainda compete | Apaga o environment |
| Como o trabalho escolhido entra no seu branch? | `promote --git` materializa e adiciona esses arquivos numa worktree existente e cria um commit | `merge` conserva os commits do environment, ou `apply` prepara o diff |
| Quem executa o código? | Você. O Parabok guarda a árvore e os números que você informa | O agente executa comandos dentro do container |
| O que isola a execução? | Nada. O workspace é um diretório que você já tem | O container e a worktree |
| Para quem serve | Um pesquisador ou um engenheiro comparando abordagens medidas, com ou sem agente | Agentes em paralelo que não podem mexer no seu checkout |

### Tradeoffs, pelo objetivo

Você quer comparar abordagens por números. Use o Parabok. Um pipeline de costura, uma regra de integração ou um armazenamento de comandas é uma pergunta: os mesmos números, várias crenças, e uma lista que pode guardar mais de uma tentativa porque cada uma vence num número diferente. O container-use guarda cada protótipo num branch e mostra os comandos. Ele não diz quais tentativas ainda competem, e não guarda a crença ao lado dos números.

Deixar agentes trabalharem em paralelo sem colidir. Use o container-use. Cada agente recebe um container e um branch, você acompanha o log, e faz merge ou apaga. O Parabok não sobe esse container, não esconde a execução da sua árvore de trabalho e não grava o histórico do shell.

Guardar o Git para a decisão. Use o Parabok quando as tentativas abandonadas devem ficar fora do histórico do branch. Use o container-use quando você quer essas tentativas como branches para fazer checkout, e aceita os commits do agente até o merge ou o apply.

Precisa dos dois. Um agente pode experimentar dentro de um environment do container-use. A tentativa que você quer lembrar — a crença, os números e se ela ainda compete — é um registro Parabok dos arquivos que você conserva. O container explica como a execução foi isolada. O Parabok explica o que a execução afirmava e como ela foi medida.

## Licença

O Parabok é publicado sob a BSD 3-Clause License. Você pode usar, estudar, modificar e distribuir, inclusive para fins comerciais, desde que conserve o aviso de direitos autorais, a lista de condições e a isenção de garantia. Veja `LICENSE`.

## Caso A. Um problema matemático

Você está integrando uma função suave num intervalo fechado. Dois números importam: a distância da resposta até o valor verdadeiro, e quantas vezes a regra avalia a função. Menor é melhor nos dois. Cada regra é uma tentativa. O Git recebe só a regra que você aprova.

```bash
mkdir -p integral
printf 'trapezoid\n' > integral/rule.txt
parabok init
parabok --format text campaign create integral \
  --metric residual:lower \
  --metric evaluations:lower
parabok --format text seed \
  --campaign integral \
  --path integral \
  --premise "a regra do trapézio basta para um integrando suave" \
  --assumption "o integrando é suave num intervalo fechado" \
  --intent "um resíduo abaixo de 1e-6" \
  --agent researcher
```

O comando imprime o id da variante. Chame-o de `<trapezio>`. Edite `integral/rule.txt` para a implementação de Simpson e grave essa tentativa. O record usa a variante atual do workspace como pai.

```bash
printf 'adaptive-simpson\n' > integral/rule.txt
parabok --format text record \
  --workspace integral \
  --edge mutate \
  --premise "Simpson adaptativo gasta menos avaliações num integrando suave" \
  --assumption "o integrando é suave num intervalo fechado" \
  --intent "um resíduo abaixo de 1e-8" \
  --agent researcher
```

Chame esse id de `<simpson>`. Edite de novo e grave uma expansão em série. Chame-a de `<serie>`.

Pontue cada tentativa com as duas métricas. Estes números contam a história; não são uma execução real:

```bash
parabok --format text score --key trapezio-1 --variant <trapezio> --metric residual=1.4e-3 --metric evaluations=400
parabok --format text score --key simpson-1 --variant <simpson> --metric residual=2.1e-8 --metric evaluations=80
parabok --format text score --key serie-1 --variant <serie> --metric residual=4.0e-10 --metric evaluations=360
```

Todo `score` leva um `--key` à sua escolha (1 a 128 caracteres de `A-Za-z0-9._:-`). Uma chave representa uma tentativa: se uma chamada expirar, envie de novo com a mesma chave e os mesmos números. A resposta diz `duplicate: true` e nada novo é gravado. A mesma chave com outros números falha com `idempotency_conflict`.

Um store gravado pela 0.1.2 pode guardar um trial medido como `-0.0`, cujo id deixou de bater com os números. A próxima leitura dessa variante o repara sozinha, sem comando a rodar. O trial mantém seus números e seu horário. Se outro trial idêntico já ocupa o id reparado, os dois viram um só. Um trial que falha na checagem por qualquer outro motivo nunca é tocado e continua falhando com `integrity_failure`.

Simpson vence o trapézio nos dois números, então a tentativa do trapézio sai da lista do que ainda compete. Simpson e a série permanecem: Simpson usa menos avaliações, a série tem o erro menor. Nenhum dos dois vence nos dois números.

```bash
parabok --format text frontier --campaign integral
parabok --format text why <trapezio>
parabok --format text compare <simpson> <serie>
parabok --format text recall --campaign integral --query "Simpson"
```

`why` na tentativa do trapézio nomeia quem venceu e a métrica, e diz que o motivo não foi gravado. Rejeite só se você decidiu que a regra em si acabou:

```bash
parabok --format text reject --variant <trapezio> \
  --reason "Simpson a domina num intervalo suave"
```

Quando o integrando é singular, a premissa muda. Isso não é um ajuste pequeno da mesma ideia:

```bash
printf 'substitution-then-simpson\n' > integral/rule.txt
parabok --format text record \
  --workspace integral \
  --edge revise_premise \
  --premise "uma singularidade no extremo pede uma substituição antes de Simpson" \
  --assumption "o integrando explode num extremo" \
  --intent "um resíduo abaixo de 1e-6 na integral singular" \
  --agent researcher
```

Pontue essa tentativa nova com os números dela. Não copie os números do intervalo suave. Promova para o Git a tentativa em que você confia:

```bash
parabok --format text promote --variant <serie> --git .
```

## Caso B. Costura de imagens

Você está juntando fotos numa imagem só. Três números importam: o erro da emenda, o tempo e quanto da cena ficou coberto. Emenda e tempo menores são melhores. Cobertura maior é melhor. Cada método é uma tentativa. Você pode guardar todo método que é o melhor em alguma coisa, e copiar para o Git só o que escolher.

```bash
mkdir -p stitch
printf 'global-homography\n' > stitch/method.txt
parabok init
parabok --format text campaign create stitch \
  --metric seam:lower \
  --metric runtime_ms:lower \
  --metric coverage:higher
parabok --format text seed \
  --campaign stitch \
  --path stitch \
  --premise "uma homografia basta quando a cena é quase planar" \
  --assumption "o movimento da câmera é um único plano" \
  --intent "cobrir a sobreposição sem uma emenda visível" \
  --agent researcher
```

Troque o método, grave e pontue. O pai é o workspace que você acabou de semear.

```bash
printf 'local-mesh\n' > stitch/method.txt
parabok --format text record \
  --workspace stitch \
  --edge mutate \
  --premise "uma malha local absorve a paralaxe que uma homografia não absorve" \
  --assumption "a cena tem paralaxe leve" \
  --intent "aumentar a cobertura sem rasgar a sobreposição" \
  --agent researcher

printf 'seam-aware-blend\n' > stitch/method.txt
parabok --format text record \
  --workspace stitch \
  --edge mutate \
  --premise "uma mistura consciente da emenda esconde o erro residual da malha" \
  --assumption "a malha já alinha a sobreposição" \
  --intent "cortar o erro da emenda sem perder cobertura" \
  --agent researcher
```

Chame os três ids de `<homografia>`, `<malha>` e `<mistura>`.

```bash
parabok --format text score --key homografia-1 --variant <homografia> --metric seam=0.42 --metric runtime_ms=80 --metric coverage=0.71
parabok --format text score --key malha-1 --variant <malha> --metric seam=0.18 --metric runtime_ms=640 --metric coverage=0.93
parabok --format text score --key mistura-1 --variant <mistura> --metric seam=0.07 --metric runtime_ms=710 --metric coverage=0.93
```

As três podem continuar na lista do que ainda compete. A homografia é a mais rápida e a menos precisa. A malha cobre mais e custa tempo. A mistura tem a emenda mais limpa, a mesma cobertura da malha e um tempo maior, então ela não apaga a malha: a malha continua mais rápida. Leia isso antes de escolher quais arquivos vão para o Git.

```bash
parabok --format text frontier --campaign stitch
parabok --format text compare <malha> <mistura>
parabok --format text why <homografia>
parabok --format text file-diff <homografia> <mistura> --path method.txt
```

Se uma experiência com malha rasgou a sobreposição, grave a volta com `--edge revert` e uma premissa que diga o que falhou. Promova a mistura quando essa for a árvore que você quer no Git:

```bash
parabok --format text promote --variant <mistura> --git .
```

## Caso C. SQL ou banco de documentos num SaaS de restaurante

Você está escolhendo o banco por trás da venda de comandas. A API HTTP e os testes continuam os mesmos. SQL e um banco de documentos são duas tentativas posteriores dessa única pergunta. Uma campanha tem uma primeira versão, não duas.

As métricas são a latência de cauda, as escritas perdidas durante uma partição e a conta mensal. Menor é melhor nas três.

```bash
mkdir -p orders
printf 'api-and-tests\n' > orders/store.txt
parabok init
parabok --format text campaign create orders \
  --metric p95_ms:lower \
  --metric lost_writes:lower \
  --metric monthly_usd:lower
parabok --format text seed \
  --campaign orders \
  --path orders \
  --premise "a comanda é a unidade de venda e o armazenamento ainda não foi decidido" \
  --assumption "um salão, uma comanda aberta por mesa" \
  --intent "escolher um armazenamento que não perde uma comanda paga" \
  --agent researcher
```

```bash
printf 'postgresql\n' > orders/store.txt
parabok --format text record \
  --workspace orders \
  --edge mutate \
  --premise "uma tabela de comandas no PostgreSQL mantém a comanda durável" \
  --assumption "um primário basta para uma região" \
  --intent "zero escritas perdidas sob partição" \
  --agent researcher

printf 'document\n' > orders/store.txt
parabok --format text record \
  --workspace orders \
  --edge mutate \
  --premise "um documento por comanda evita um join no caminho quente" \
  --assumption "uma escrita perdida pode ser repetida pelo cliente" \
  --intent "uma conta menor e um p95 menor" \
  --agent researcher
```

O pai do record do documento é o workspace do PostgreSQL, porque o record segue o marcador do workspace. Se as duas tentativas precisam ramificar do seed da API, materialize o seed num segundo diretório antes do segundo record:

```bash
parabok --format text materialize --variant <api> --into orders-doc
# edite orders-doc/store.txt e então:
parabok --format text record \
  --workspace orders-doc \
  --parent <api> \
  --edge mutate \
  --premise "um documento por comanda evita um join no caminho quente" \
  --assumption "uma escrita perdida pode ser repetida pelo cliente" \
  --intent "uma conta menor e um p95 menor" \
  --agent researcher
```

Pontue os dois armazenamentos. Nenhum conjunto de números domina o outro: o PostgreSQL não perde escritas e custa mais; o banco de documentos é mais rápido, mais barato e perde escritas.

```bash
parabok --format text score --key postgres-1 --variant <postgres> --metric p95_ms=48 --metric lost_writes=0 --metric monthly_usd=220
parabok --format text score --key documento-1 --variant <documento> --metric p95_ms=19 --metric lost_writes=3 --metric monthly_usd=90
parabok --format text frontier --campaign orders
parabok --format text compare <postgres> <documento>
```

Os dois armazenamentos podem continuar valendo a pena, porque cada um vence num número diferente. A escolha é sua. Se uma comanda perdida no caixa é inaceitável, escreva isso. Essa frase é a decisão. Os números sozinhos não descartam a tentativa:

```bash
parabok --format text reject --variant <documento> \
  --reason "uma comanda perdida durante uma partição não é aceitável no caixa"
parabok --format text promote --variant <postgres> --git .
```

## Ler a campanha

Estes comandos respondem a uma pessoa que não estava na sessão. `frontier` lista as tentativas que ainda competem. `context` é o mapa da pergunta: quem tentou o quê, e como as tentativas se ligam. `tui` é o mesmo mapa no terminal. `web` é o mesmo mapa no navegador.

```bash
parabok --format text frontier
parabok --format text context
parabok tui
parabok web
```

`parabok web` escuta em `127.0.0.1:9420`. `parabok guide` é um mapa curto da pergunta aberta e dos comandos. `parabok assistant` é a explicação que um agente deve ler, no idioma do computador.

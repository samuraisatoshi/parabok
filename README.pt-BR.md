<p align="center">
  <img src="docs/assets/parabok-banner.svg" alt="Parabok — Grafo de Hipóteses e Fronteira de Pareto Fora do Git" width="760" />
</p>

**Parabok** (*parabok*, verbo transitivo: "escolher, separar o bom do ruim" — do tupi antigo, língua indígena clássica do Brasil da família tupi-guarani, ancestral do nheengatu amazônico) mantém fora do Git as tentativas que falharam durante o trabalho de um agente.

# Parabok

[English](README.md) · [Português](README.pt-BR.md)

O Parabok é o lugar em que um agente de código guarda as tentativas que não devem virar commit.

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

Com Conda (ambientes Python / Dados / ML):

```bash
conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

Ou globalmente com Pixi:

```bash
pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

<sub>Os pacotes são gerados com `rattler-build` e publicados automaticamente no `prefix.dev` (`samuraisatoshi/tap`) nas releases estáveis `v*`. Receita upstream do `conda-forge`: [`conda-forge/staged-recipes#36472`](https://github.com/conda-forge/staged-recipes/pull/36472) (*em revisão* — após o merge, `conda install -c conda-forge parabok` funcionará diretamente). Veja [`addons/conda/README.md`](addons/conda/README.md).</sub>

Ou gere o binário `parabok` a partir deste repositório:

```bash
cargo build --release -p parabok-cli
install -m 755 target/release/parabok ~/.local/bin/parabok
```

Os arquivos de release, quando publicados, cobrem nove targets base: Linux `x86_64` e `arm64` (`gnu` com glibc >= 2.35 e `musl` estático), Raspberry Pi 32-bit `armv7` (`musl` estático), macOS Apple Silicon e `x86_64` (`.tar.gz`), mais Windows `x86_64` e `arm64` (`.zip`). Três arquivos adicionais `-headless` em `musl` estático (`x86_64`, `aarch64`, `armv7`) omitem o servidor `web`, a interface web e a `tui` para VMs de agentes em nuvem e Raspberry Pi. Cada arquivo traz o binário, o `LICENSE`, o `NOTICE` e o `THIRD-PARTY-NOTICES`. O `SHA256SUMS` lista os 12 arquivos; confira um download com `sha256sum --ignore-missing -c SHA256SUMS`.

Para VMs de agentes em nuvem (Gemini/Antigravity, GrokBot, Claude Code Web, Codex, Cursor, Copilot), containers e Raspberry Pi, use o instalador sem `sudo` (`install.sh`) ou `ghcr.io/samuraisatoshi/parabok:latest` (`linux/amd64` e `linux/arm64`, `FROM scratch` com o binário headless estático). Veja [docs/cloud-agents.md](docs/cloud-agents.md).

A saída padrão é JSON. Use `--format text` quando quiser frases. As frases seguem o idioma do computador (`LC_ALL`, depois `LC_MESSAGES`, depois `LANG`). O inglês é o recurso quando o idioma não é identificado. Estes quatro valores de status no JSON não dependem do idioma: `on_frontier`, `superseded`, `rejected`, `unmeasured`.

## Agentes LLM

Uma pessoa lê esta página. Um agente que vai usar a ferramenta roda `parabok assistant` antes de explicar o Parabok ou chamar outro comando. A resposta volta no idioma do computador. Se você registra `parabok mcp`, essa mesma resposta é a ferramenta `assistant`.

A resposta tem oito partes: `indice`, `objetivo`, `recursos`, `como-usar`, `boas-praticas`, `exemplos`, `mau-uso`, `trade-offs`. Leia nessa ordem e pare quando a pergunta já tiver resposta.

### CLI

```bash
parabok assistant
parabok --format text assistant
parabok assistant --part como-usar
```

O padrão é JSON. `lang` é o idioma (`en-US` quando a língua falta ou é desconhecida). `documents` é o contrato: cada item tem `id`, `source`, `text` e `metadata`. `index` diz a um agente que também tem o MCP do Ukar para enviar esse array `documents` ao `rag.index` uma vez. A busca seguinte usa `rag.search`. `--part` devolve um documento. Uma parte desconhecida é erro (`unknown assistant document`).

O trabalho passa pelo mesmo binário. `seed`, `record`, `score`, `frontier`, `why`, `recall`, `compare`, `reject`, `promote`, `capabilities`, `doctor` e `export` são os verbos. `seed`, `record`, `reject`, `promote` e `spend` aceitam tags repetíveis `--ref chave=valor` (fora do hash BLAKE3 da hipótese); `export [--campaign] [--include all|frontier|rejections|promotions|spends] [--since <ms|ISO-8601>] [--ref chave=valor] [--layout json|tsv]` gera um snapshot determinístico para governança e sincronização de ledgers. Não abra `.parabok/graph.sqlite`, o log nem o pack. No JSON, leia o campo `status`. Os quatro valores continuam `on_frontier`, `superseded`, `rejected` e `unmeasured`. A frase traduzida é para uma pessoa.

Mantenha `.parabok/` em disco local. Um store em pasta de rede, ou em Dropbox, OneDrive, iCloud Drive ou pasta sincronizada parecida, faz todo comando acrescentar um item em `warnings` com `code` `shared_folder`; resultado em lista mantém o formato e o aviso vai para stderr. Processos na mesma máquina tomam uma trava de arquivo no log de objetos e esperam um tempo limitado, depois falham com `store_busy`.

Um agente lê a campanha com `parabok context --view summary` (a ferramenta `context` do MCP responde assim por padrão): a fronteira, os becos sem saída com o motivo, o que ainda falta medir e `next`. Custa menos de 3 KB com 30 hipóteses, onde o mapa completo custa 19 KB, e continua limitado conforme a campanha cresce. `--view tree` é uma tabela com todas as hipóteses, o pai e quem a superou; `--view full` é o mapa inteiro. Os ids são curtos (12 hex ou mais, sempre resolvíveis); `--ids full` dá 64 hex. Uma tabela declara `cols` uma vez e manda um array por linha; `n` é o tamanho real e `omitted` as linhas cortadas por `--limit`.

Toda escrita (`record`, `score`, `reject`) responde com `status` e com `next`: um array JSON com o próximo passo que faz a campanha avançar (vazio quando não há passo), por exemplo `[{"do":"score","variant":ID,"metrics":[...]}]` ou `[{"do":"record","parent":ID}]`. O `score` diz também `entered` (a fronteira agora tem esta hipótese) e, quando superou uma ou mais hipóteses da fronteira, `beat` (os ids que ele tirou da fronteira). Siga o `next` em vez de reler a campanha; um `score` repetido não informa mudança.

`score --from-trace ARQUIVO` (ou `-` para stdin) lê um arquivo `tlcrs.trace.v1` escrito por `tlc-rs --tlcrs-trace-json=ARQUIVO` e deriva `violations` (0 ou 1), `proof` (0 ou 1), `dead_actions` e `states`; guarda as que a campanha declara e pode ser combinado com `--metric` para as demais. Sem `--key`, a chave é `tlc:` mais um hash do veredito, então ler o mesmo resultado duas vezes dá `duplicate`. Uma execução que não decidiu a afirmação (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) é recusada com `context.field`. O Parabok nunca executa o tlc-rs.

### MCP

`parabok mcp` fala MCP em stdio por padrão, ou Streamable HTTP com `parabok mcp --http 127.0.0.1:6589` (`POST /mcp`, `GET /mcp` com notificações SSE, `DELETE /mcp`, `GET /healthz`, `--bearer-env <VAR>` opcional e `--allow-remote` para bind não-loopback). As chamadas de ferramentas executam in-process com isolamento thread-local e nunca expõem comandos CLI-only.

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

Chame a ferramenta `assistant` primeiro, com o argumento opcional `part` (ou chame `capabilities` / `doctor` para inspecionar o binário e a integridade do repositório). As outras ferramentas são os verbos da CLI. Passe `repo`, defina `PARABOK_REPO` ou anuncie MCP `roots` quando a campanha não está no diretório atual do servidor. `tui`, `web`, `serve`, `obsidian`, `mcp` e `setup` são para uma pessoa: não são listados e recusam sob o MCP. Todo schema de entrada é fechado. Campo desconhecido, tipo errado, valor fora das opções ou argumento obrigatório ausente falha com `invalid_arguments` e `context.field`; o erro nunca traz texto do parser da linha de comando. O resultado vem como texto e como `structuredContent` (um array vira `{"items": [...]}`), as ferramentas de leitura publicam um `outputSchema` e toda ferramenta traz `readOnlyHint`, `destructiveHint`, `idempotentHint` e `openWorldHint`.

O servidor também oferece o prompt `research_loop` (`prompts/list`, `prompts/get`, argumentos opcionais `campaign` e `repo`). Um runner pode listá-lo como comando pronto. O texto são os documentos `como-usar` e `boas-praticas` do `parabok assistant`, no idioma do computador, então não há segunda cópia para manter.

#### Ser avisado quando a fronteira muda

A fronteira de cada campanha é o recurso MCP `parabok://campaign/<nome>/frontier` (ou `parabok://campaign/<nome>/frontier?repo=<caminho-urlencoded>` em sessões multi-workspace, `resources/list`, `resources/read`). Quando o cliente anuncia `capabilities.roots`, o servidor consulta `roots/list` (e atualiza em `notifications/roots/list_changed`) e monitora cada repositório de forma independente. Um agente que espera outros agentes chama `resources/subscribe` uma vez. O servidor então envia `notifications/resources/updated` até 2 segundos depois de uma mudança nessa fronteira, e não envia nada quando uma escrita deixa a fronteira como estava. O servidor olha cada pasta monitorada duas vezes por segundo e só lê a fronteira de novo quando um arquivo mudou. O aviso é uma dica, não o dado: leia o recurso, ou chame `frontier`, para saber a verdade. `resources/unsubscribe` interrompe o aviso. O contrato operacional canônico também está exposto como os recursos MCP `parabok://contract` e `parabok://contract/<part>` (`resources/list`, `resources/templates/list`, `resources/read`).

#### Configurar um runner

`parabok setup <runner>` suporta todos os seis harnesses — `claude-code` (`.mcp.json`), `opencode` (`opencode.json`), `antigravity` (`.agents/plugins/parabok/mcp_config.json` + `plugin.json`), `cursor` (`.cursor/mcp.json`), `grok` (`.grok/mcp.json`), `codex` (bloco gerenciado em `.codex/config.toml`) ou `all` — com `--transport stdio|http` e `--url`. Em modo `stdio`, sobe o comando (`--command`, padrão `parabok` no `PATH`) e valida as ferramentas e o prompt `research_loop` antes de gravar. Outras entradas e chaves ficam intactas (inclusive blocos `# BEGIN UKAR-MCP MANAGED` em `.codex/config.toml`). Arquivos que não podem ser mesclados com segurança são recusados sem alteração. `--dry-run` mostra o resultado sem gravar nada. Uma pessoa executa o `setup`; ele não é uma ferramenta MCP.

#### Contratos canônicos de integração

Para consumidores e orquestradores externos, os contratos canônicos de provedor do Parabok ficam em `docs/contracts/`:
- `docs/contracts/plugin-cli-contract.md` — descoberta do binário, `capabilities`, `doctor` somente leitura e contrato JSON de erros.
- `docs/contracts/mcp-transport-and-workspace-contract.md` — transportes `stdio` / Streamable HTTP, multi-workspace `roots` / `?repo=`, invariantes de segurança e formatos dos 6 harnesses.
- `docs/contracts/governance-export-and-refs-contract.md` — tags de correlação `--ref`, schemas JSON/TSV de `export` e taxonomia canônica de status de hipótese.

## Uma campanha

Uma campanha é uma pergunta. Você nomeia os números antes da primeira tentativa. `lower` significa que o número menor é melhor. `higher` significa que o número maior é melhor.

```bash
parabok init
parabok --format text campaign create integral \
  --metric residual:lower \
  --metric evaluations:lower
```

O nome da campanha tem de 1 a 64 caracteres de `A-Za-z0-9._-`.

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

## Licença

**100% Open Source Aprovado pela OSI (`AGPL-3.0-only`)** — veja [LICENSE](LICENSE) e [NOTICE](NOTICE):

- **Copyleft Forte e Reciprocidade em Rede/SaaS (`AGPL-3.0-only`, Seções 5 e 13):** o Parabok é livre para usar, estudar, modificar e distribuir sob a GNU Affero General Public License v3.0. Quem fizer fork, incorporar o Parabok em um produto, distribuir uma versão modificada ou operar uma versão modificada em rede/SaaS deve licenciar a obra resultante sob `AGPL-3.0-only` e disponibilizar o código-fonte correspondente completo.
- **Atribuição Obrigatória ([NOTICE](NOTICE), Seção 7(b)):** todas as redistribuições, forks, produtos derivados e implantações devem preservar os avisos de copyright e manter referência clara ao projeto original (**Parabok**, `https://github.com/samuraisatoshi/parabok`) e ao autor original (**Júlio Fábio Chagas (Samuraisatoshi)**).
- **Avisos de Terceiros ([THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES)):** avisos consolidados de copyright e licença das dependências open source linkadas estaticamente (crates Rust, SQLite, biblioteca padrão Rust e `musl` libc), verificados no CI contra o `Cargo.lock`.
- **Contribuições:** PRs (incluindo contribuições independentes assistidas por IA) são bem-vindos sob [CONTRIBUTING.pt-BR.md](CONTRIBUTING.pt-BR.md) no modelo padrão entrada = saída (`AGPL-3.0-only`) — você mantém seu copyright.

## Caso A. Um problema matemático

Você está integrando uma função suave num intervalo fechado. Dois números importam: a distância da resposta até o valor verdadeiro, e quantas vezes a regra avalia a função. Menor é melhor nos dois. Cada regra é uma tentativa. O Git recebe só a regra que você aprova. Os Casos A, B e C rodam dentro de uma worktree Git existente (execute `git init` antes em uma pasta nova antes de chamar `promote --git .`).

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

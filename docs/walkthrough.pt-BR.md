# Guia Prático de CLI e Casos Resolvidos

[English](walkthrough.md) · [Português](walkthrough.pt-BR.md)

Este guia percorre o fluxo direto pela CLI do Parabok e traz três exemplos completos (integração numérica, costura de imagens e escolha de banco de dados).

> **Usando um agente de código via MCP?** Você não precisa decorar estes subcomandos — veja [Boas Práticas e Prompts em Linguagem Natural](best-practices.pt-BR.md) para prompts com `mcp parabok <pedido>`.

## Fluxo principal da CLI

`seed`, `record`, `score`, `frontier`, `why`, `recall`, `compare`, `reject`, `promote`, `capabilities`, `doctor`, `export` e `assistant` são os verbos principais. A saída padrão é JSON; use `--format text` para frases humanas.

- **Tags de correlação e exportação determinística:** `seed`, `record`, `reject`, `promote` e `spend` aceitam tags repetíveis `--ref chave=valor` (fora do hash BLAKE3 da hipótese). `export [--campaign] [--include all|frontier|rejections|promotions|spends] [--since <ms|ISO-8601>] [--ref chave=valor] [--layout json|tsv]` gera um snapshot determinístico.
- **Visões resumidas da campanha:** `parabok context --view summary` mostra a fronteira ativa, becos sem saída com motivos, rascunhos sem medição e os próximos passos (`next`). `--view tree` exibe uma tabela compacta de pais e vencedoras; `--view full` traz o mapa inteiro.
- **Pontuação por trace (`tlc-rs`):** `score --from-trace ARQUIVO` (ou `-` para stdin) lê `tlcrs.trace.v1` e deriva `violations`, `proof`, `dead_actions` e `states` conforme as métricas declaradas na campanha.
- **Trava de promoção:** `promote --dest <dir>` materializa os arquivos e `promote --git <checkout>` adiciona e cria um commit em uma worktree Git existente. Ambos recusam hipóteses fora da fronteira (`not_on_frontier`), salvo override explícito no terminal humano com `--force --reason "<motivo>"` sob `PARABOK_FORCE_PROMOTE` (`deny` por padrão, `tty` ou `allow`; indisponível no MCP). Repetir a mesma promoção retorna `already_promoted`.
- **Contrato canônico:** rode `parabok assistant` (ou `parabok assistant --part <seção>`) para ler o contrato operacional direto do binário instalado. Nunca abra `.parabok/graph.sqlite`, `objects.log` ou `objects.pack` diretamente.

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

# Boas Práticas e Prompts em Linguagem Natural

[English](best-practices.md) · [Português](best-practices.pt-BR.md)

Com o Parabok conectado via MCP ([Guia de MCP e Harnesses](mcp-harnesses.pt-BR.md)), você **não** precisa decorar nomes de tools (`seed`, `record`, `score`, `frontier`, `reject`, `promote`) nem flags da CLI.

## 1. O atalho principal: linguagem natural com `mcp parabok <pedido>`

Basta descrever o que você quer em linguagem natural começando por **`mcp parabok`**:

```text
mcp parabok <o que você quer fazer>
```

O agente consulta o contrato operacional do Parabok (`assistant` / `research_loop`) e escolhe automaticamente as leituras, gravações, arestas de linhagem e checagens de fronteira corretas.

## 2. Exemplos de prompts prontos para copiar

### Iniciar ou retomar uma sessão
```text
mcp parabok me situe na campanha ativa, diga o que ainda está na fronteira e o que falhou até agora
```
```text
mcp parabok busque hipóteses anteriores que mencionam cache ou fallback e explique por que venceram ou perderam
```

### Criar campanha e baseline
```text
mcp parabok crie uma campanha para o reranker de busca medindo p95_ms (menor) e recall (maior), e faça o seed desta pasta
```

### Gravar nova tentativa (mutação)
```text
mcp parabok grave esta camada de cache como mutação do baseline, registrando a premissa de que pular entradas frias reduz o p95 sem piorar o recall
```

### Anexar medições reais de benchmark
```text
mcp parabok pontue a hipótese atual com p95_ms=18.5 e recall=0.92 medidos no nosso benchmark
```
*(Dica: se a execução gerar trace do `tlc-rs`, peça: `mcp parabok pontue a hipótese atual usando o arquivo trace.json`.)*

### Comparar trade-offs na fronteira
```text
mcp parabok compare as candidatas restantes na fronteira e explique os trade-offs em linguagem simples
```

### Revisar uma premissa quebrada vs. sintetizar duas ideias
```text
mcp parabok revise a premissa — nossa suposição anterior sobre chaves uniformes falhou; grave esta nova abordagem como revisão de premissa
```
```text
mcp parabok sintetize a hipótese do cache rápido com a do reranker exato em uma única candidata combinada
```

### Encerrar um caminho explicitamente com motivo
```text
mcp parabok rejeite a heurística de atalho porque ela viola o isolamento entre clientes
```

### Promover de forma limpa para o Git
```text
mcp parabok promova a hipótese vencedora da fronteira para um commit limpo no Git nesta worktree
```

### Correlacionar tickets e exportar resumo para revisão
```text
mcp parabok marque este experimento com ticket=PERF-42 e exporte o resumo da fronteira e das rejeições para revisão de arquitetura
```

## 3. Boas práticas de engenharia

| Prática | Por que importa |
| --- | --- |
| **Declare as métricas antes de explorar** | Mantém todas as tentativas comparáveis sob um único critério claro. |
| **Registre apenas medições reais** | Nunca invente nem copie notas antigas para uma hipótese nova; ensaios parciais ficam `unmeasured` até completar todas as métricas. |
| **Deixe a fronteira de Pareto preservar trade-offs** | Evite achatar objetivos conflitantes (velocidade vs. acurácia, custo vs. durabilidade) em notas ponderadas arbitrárias. |
| **Separe `superseded` de `rejected`** | Perder um benchmark é uma observação (`superseded`). Rejeitar uma ideia é uma decisão deliberada (`rejected`) que sempre exige motivo humano. |
| **Use `--key` em medições automatizadas** | Reenviar um `score` após timeout com a mesma chave retorna `duplicate: true` com segurança em vez de duplicar ensaios. |
| **Mantenha o `.parabokignore` limpo** | Exclua caches de build, logs temporários e artefatos gerados para que o hash Merkle reflita só código relevante. |
| **Registre apenas tokens observados no `spend`** | O gasto de tokens é um livro-caixa neutro — nunca métrica, orçamento ou estimativa. |
| **Mantenha um `.parabok/` por repositório** | Evita contaminação entre workspaces; veja [Guia de MCP e Harnesses](mcp-harnesses.pt-BR.md#4-evitando-vazamento-entre-workspaces). |

## 4. Antipadrões a evitar

- **Abrir `.parabok/graph.sqlite`, `objects.log` ou `objects.pack` diretamente:** o executável `parabok` (e seu servidor MCP) é o único contrato público.
- **Forçar promoções rotineiramente:** `promote` recusa hipóteses fora da fronteira por padrão (`not_on_frontier`). Use `--force --reason` só intencionalmente pelo terminal humano quando `PARABOK_FORCE_PROMOTE` permitir (indisponível no MCP).
- **Pular a premissa:** um snapshot sem *por que* você tentou aquilo obriga a próxima sessão a adivinhar sua intenção.
- **Usar branches do Git como diário de experimentos junto com o Parabok:** deixe a exploração no Parabok e leve para o Git apenas a decisão aprovada.

## Próximos passos

- Veja o fluxo completo pela CLI e os Casos A/B/C: **[Guia Prático de CLI e Casos Resolvidos](walkthrough.pt-BR.md)**
- Revise o isolamento multi-workspace no MCP: **[Guia de MCP e Harnesses](mcp-harnesses.pt-BR.md)**

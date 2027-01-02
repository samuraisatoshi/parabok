<p align="center">
  <img src="docs/assets/parabok-banner.svg" alt="Parabok — Grafo de Hipóteses e Fronteira de Pareto Fora do Git" width="760" />
</p>

<p align="center">
  <a href="https://doi.org/10.5281/zenodo.25841280"><img src="https://img.shields.io/badge/Zenodo-DOI%2010.5281%2Fzenodo.25841280-0e6b74" alt="Zenodo Preprint DOI" /></a>
  <a href="https://youtu.be/5locc7rBlzg"><img src="https://img.shields.io/badge/YouTube-Walkthrough-cc0000" alt="Vídeo no YouTube" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0--only-0f2942" alt="Licença AGPL-3.0-only" /></a>
</p>

**Parabok** (*parabok*, verbo transitivo: "escolher, separar o bom do ruim" — do tupi antigo, língua indígena clássica do Brasil da família tupi-guarani, ancestral do nheengatu amazônico) mantém as tentativas experimentais fora do Git, preservando a evidência por trás de cada decisão.

# Parabok

[English](README.md) · [Português](README.pt-BR.md)

Agentes de código e engenheiros testam várias alternativas antes de chegar a uma única mudança limpa. O Git impõe uma escolha ruim: transformar cada tentativa provisória em commit e soterrar a decisão real sob ruído experimental, ou comprimir tudo e apagar por que outras ideias perderam.

**O Parabok adiciona um Plano de Exploração local ao lado do Git — sem substituí-lo.**

Cada tentativa é gravada fora do histórico Git como uma **hipótese** que reúne premissa em linguagem humana, pressupostos, linhagem, árvore de arquivos Merkle endereçada por conteúdo e medições reais. Uma **fronteira de Pareto** mantém visíveis todos os trade-offs não dominados lado a lado, enquanto **rejeições** explícitas guardam o motivo por escrito. Apenas a hipótese aprovada é promovida para um commit limpo no Git ou para uma pasta de destino.

- **Mesmo registro para pessoas e agentes:** inspecione visualmente com `parabok web` ou `parabok tui`, automatize via CLI em JSON ou conecte qualquer agente de código via MCP (`parabok mcp`).
- **Sem decorar nomes de tools:** com o MCP configurado, fale em linguagem natural usando **`mcp parabok <pedido>`** (veja [Boas Práticas e Prompts em Linguagem Natural](docs/best-practices.pt-BR.md)).
- **Base formal e artigo:** leia o [Preprint no Zenodo (EN + PT-BR)](https://doi.org/10.5281/zenodo.25841280), assista ao [vídeo explicativo](https://youtu.be/5locc7rBlzg) ou confira o modelo limitado em [TLA+/TLC](TLA.pt-BR.md).

## Conceitos essenciais

| Conceito | Significado |
| --- | --- |
| **Campanha** | Uma pergunta comparável e as métricas declaradas antecipadamente (`lower` ou `higher` é melhor). |
| **Hipótese** | Uma árvore de arquivos candidata ligada à sua premissa, pressupostos, intenção e relação com o pai. |
| **Ensaio (`score`)** | Medições reais anexadas a uma hipótese sem alterar sua identidade. |
| **Fronteira de Pareto** | Todas as hipóteses completas que nenhuma outra não rejeitada supera em todas as métricas. |
| **Promover (`promote`)** | Materializa a hipótese aprovada da fronteira em uma pasta (`--dest`) ou em um commit limpo no Git (`--git`). |

## Instalação por plataforma

### macOS e Linux (Homebrew)

```bash
brew tap samuraisatoshi/tap
brew install samuraisatoshi/tap/parabok
```

### Windows (Scoop)

```powershell
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok
```

### Conda e Pixi (`prefix.dev` + `conda-forge`)

```bash
conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

Ou globalmente com Pixi:

```bash
pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

<sub>Receita upstream do `conda-forge`: [`conda-forge/staged-recipes#36472`](https://github.com/conda-forge/staged-recipes/pull/36472) (*em revisão* — após o merge, `conda install -c conda-forge parabok` funcionará diretamente).</sub>

### Linux, Raspberry Pi e VMs de Agentes em Nuvem (`install.sh` sem `sudo` / OCI)

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
```

Imagem de contêiner (`linux/amd64`, `linux/arm64`, `FROM scratch` com binário estático headless):

```dockerfile
COPY --from=ghcr.io/samuraisatoshi/parabok:latest /parabok /usr/local/bin/parabok
```

> Precisa de diagnóstico, correções por plataforma, verificação de `SHA256SUMS` ou compilação a partir do código-fonte? Comece pelo **[Guia de Setup](docs/setup-guide.pt-BR.md)**.

## Primeiros passos em linguagem natural (MCP)

Com o Parabok registrado no seu agente de código ([Guia de MCP e Harnesses](docs/mcp-harnesses.pt-BR.md)), você **não** precisa decorar nomes de tools nem flags da CLI — basta escrever:

```text
mcp parabok crie uma campanha para o reranker de busca medindo p95_ms (menor) e recall (maior), e faça o seed desta pasta
mcp parabok grave esta camada de cache como mutação do baseline explicando por que esperamos menor latência
mcp parabok compare as candidatas atuais da fronteira e explique os trade-offs
mcp parabok rejeite a heurística de atalho porque ela viola o isolamento entre clientes
mcp parabok promova a hipótese vencedora da fronteira para um commit limpo no Git
```

## Índice de documentação

| Documento | O que cobre |
| --- | --- |
| **[Guia de Setup](docs/setup-guide.pt-BR.md)** ([en](docs/setup-guide.md)) | Verificação pós-instalação (`doctor`, `capabilities`), compilação do código-fonte e correções por plataforma (macOS, Linux, Windows, Conda/Pixi, Raspberry Pi, pastas sincronizadas). |
| **[Guia de MCP e Harnesses](docs/mcp-harnesses.pt-BR.md)** ([en](docs/mcp-harnesses.md)) | Como configurar MCP global e por projeto em Claude Code, Cursor, Codex, Antigravity, Grok e OpenCode — e como evitar vazamento entre workspaces. |
| **[Boas Práticas e Prompts em Linguagem Natural](docs/best-practices.pt-BR.md)** ([en](docs/best-practices.md)) | Exemplos práticos com `mcp parabok <pedido>`, disciplina de fronteira multiobjetivo, medição honesta e antipadrões. |
| **[Guia Prático de CLI e Casos Resolvidos](docs/walkthrough.pt-BR.md)** ([en](docs/walkthrough.md)) | Fluxo completo pela CLI, Casos A/B/C (matemática, costura de imagens, SQL vs. documentos), `score --from-trace`, `tui` e `web`. |
| **[VMs de Agentes em Nuvem, Contêineres e Raspberry Pi](docs/cloud-agents.md)** | Builds estáticos `musl` headless, imagem OCI `FROM scratch` e receitas para nuvem (Gemini/Antigravity, Grok, Claude Code Web, Codex, Cursor, Copilot, K8s). |
| **[Empacotamento Conda](addons/conda/README.md)** | Receitas CEP 13 v1 para `prefix.dev` (`samuraisatoshi/tap`) e `conda-forge`. |
| **Contratos Canônicos** | [Plugin CLI](docs/contracts/plugin-cli-contract.md) · [Transporte MCP e Workspace](docs/contracts/mcp-transport-and-workspace-contract.md) · [Exportação de Governança e Refs](docs/contracts/governance-export-and-refs-contract.md) |
| **[Artigo de Arquitetura](PAPER.pt-BR.md)** ([en](PAPER.md)) | Motivação de desenho, composição com VCS de alta escala (Scion) e [Preprint DOI no Zenodo](https://doi.org/10.5281/zenodo.25841280). |
| **[Verificação Formal (`TLA+/TLC`)](TLA.pt-BR.md)** ([en](TLA.md)) | Modelo formal limitado das regras de dominância e rejeição da fronteira ([specs/frontier](specs/frontier)). |
| **[Contribuindo](CONTRIBUTING.pt-BR.md)** ([en](CONTRIBUTING.md)) | Fluxo de desenvolvimento, branches e diretrizes de contribuição. |

## Licença

**100% Open Source Aprovado pela OSI (`AGPL-3.0-only`)** — veja [LICENSE](LICENSE), [NOTICE](NOTICE) e [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES).

- **Copyleft e reciprocidade SaaS (`AGPL-3.0-only`):** forks, produtos embarcados e implantações modificadas em rede/SaaS devem permanecer sob `AGPL-3.0-only` com código-fonte completo disponível.
- **Atribuição obrigatória ([NOTICE](NOTICE)):** preserve os avisos de copyright e dê crédito ao projeto original **Parabok** (`https://github.com/samuraisatoshi/parabok`) e ao autor original **Júlio Fábio Chagas (Samuraisatoshi)**.
- **Contribuições:** PRs (incluindo contribuições assistidas por IA) são bem-vindos sob [CONTRIBUTING.pt-BR.md](CONTRIBUTING.pt-BR.md) no modelo entrada = saída (`AGPL-3.0-only`).

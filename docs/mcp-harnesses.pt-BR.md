# Guia de MCP e Harnesses (Global vs. Projeto e Prevenção de Leaks)

[English](mcp-harnesses.md) · [Português](mcp-harnesses.pt-BR.md)

Este guia mostra como conectar o **Parabok** aos seis harnesses de código suportados — tanto **por projeto** quanto **globalmente** — e o que evitar para impedir vazamento de dados entre workspaces.

Depois de conectado, você **não** precisa decorar nomes de tools: escreva naturalmente com **`mcp parabok <pedido>`** (veja [Boas Práticas e Prompts em Linguagem Natural](best-practices.pt-BR.md)).

## 1. MCP Global vs. por Projeto: qual escolher?

| Escopo | Onde fica | Melhor para | Risco de leak |
| --- | --- | --- | --- |
| **Por projeto (padrão recomendado)** | Arquivo dentro de cada repositório (ex.: `.mcp.json`, `.cursor/mcp.json`) | Equipes, múltiplos repositórios e isolamento estrito | **Mínimo** — cada projeto amarra sua própria sessão e diretório. |
| **Global (usuário)** | Arquivo na pasta do usuário (ex.: `~/.cursor/mcp.json`, `~/.codex/config.toml`) | Conveniência pessoal entre vários projetos | **Maior se mal configurado** — depende de MCP `roots` ou `repo` explícito em cada chamada. |

> **Regra prática:** prefira configuração **por projeto** sempre que rodar múltiplos agentes ou alternar entre repositórios diferentes. Se usar configuração **global**, nunca fixe `PARABOK_REPO` globalmente (veja a [Seção 4](#4-evitando-vazamento-entre-workspaces)).

## 2. Configuração automática por projeto (`parabok setup`)

O Parabok configura qualquer harness suportado de forma idempotente no escopo **do projeto**, validando o binário e o contrato MCP antes de gravar:

```bash
# Simular sem gravar nenhum arquivo
parabok setup claude-code --dry-run

# Configurar um harness específico (stdio, padrão)
parabok setup <claude-code|cursor|codex|antigravity|grok|opencode>

# Configurar todos os seis harnesses no projeto atual
parabok setup all

# Opcional: caminho customizado do binário ou sidecar Streamable HTTP
parabok setup cursor --command /path/to/parabok
parabok setup claude-code --transport http --url http://127.0.0.1:6589/mcp
```

Garantias de segurança do `parabok setup`:
- Outros servidores MCP e chaves existentes são sempre preservados.
- No `.codex/config.toml`, o Parabok escreve apenas dentro de `# BEGIN PARABOK-MCP MANAGED` / `# END PARABOK-MCP MANAGED`, preservando blocos vizinhos.
- JSON com comentários/vírgulas finais, aninhamento `mcp.servers` no OpenCode ou seções `[mcp_servers.parabok]` não gerenciadas são recusados sem alterar o arquivo.

`parabok setup` é exclusivo da CLI (para uso humano) e não é exposto como tool MCP.

## 3. Como configurar em cada harness (projeto e global)

Para a especificação completa de transporte, consulte o [Contrato de Transporte MCP e Workspace](contracts/mcp-transport-and-workspace-contract.md).

### 3.1 Claude Code
- **Por projeto:** `.mcp.json` (`parabok setup claude-code`)
- **Global (usuário):** `~/.claude.json` (ou `claude mcp add --scope user parabok -- parabok mcp`)

Entrada `stdio` (`mcpServers.parabok`):
```json
{
  "mcpServers": {
    "parabok": {
      "type": "stdio",
      "command": "parabok",
      "args": ["mcp"]
    }
  }
}
```

Entrada Streamable HTTP:
```json
{
  "mcpServers": {
    "parabok": {
      "type": "http",
      "url": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.2 Cursor
- **Por projeto:** `.cursor/mcp.json` (`parabok setup cursor`)
- **Global (usuário):** `~/.cursor/mcp.json`

Entrada `stdio`:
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

Entrada Streamable HTTP:
```json
{
  "mcpServers": {
    "parabok": {
      "type": "http",
      "url": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.3 OpenAI Codex
- **Por projeto:** `.codex/config.toml` (`parabok setup codex`)
- **Global (usuário):** `~/.codex/config.toml`

Bloco gerenciado `stdio`:
```toml
# BEGIN PARABOK-MCP MANAGED
[mcp_servers.parabok]
command = "parabok"
args = ["mcp"]
# END PARABOK-MCP MANAGED
```

Bloco gerenciado Streamable HTTP:
```toml
# BEGIN PARABOK-MCP MANAGED
[mcp_servers.parabok]
url = "http://127.0.0.1:6589/mcp"
# END PARABOK-MCP MANAGED
```

### 3.4 Google Antigravity
- **Por projeto:** `.agents/plugins/parabok/mcp_config.json` + `plugin.json` (`parabok setup antigravity`)
- **Global (usuário):** configuração MCP de usuário (`mcp_config.json`) com o mesmo objeto `mcpServers.parabok`

Entrada `stdio`:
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

Entrada Streamable HTTP:
```json
{
  "mcpServers": {
    "parabok": {
      "serverUrl": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.5 xAI Grok / GrokBot
- **Por projeto:** `.grok/mcp.json` (`parabok setup grok`)
- **Global (usuário):** `~/.grok/mcp.json`

Entrada `stdio`:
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

Entrada Streamable HTTP:
```json
{
  "mcpServers": {
    "parabok": {
      "type": "http",
      "url": "http://127.0.0.1:6589/mcp"
    }
  }
}
```

### 3.6 OpenCode
- **Por projeto:** `opencode.json` (`parabok setup opencode`)
- **Global (usuário):** `~/.config/opencode/opencode.json`

Entrada `stdio` (`mcp.parabok` — atenção: **nunca** aninhe em `mcp.servers`):
```json
{
  "mcp": {
    "parabok": {
      "type": "local",
      "command": ["parabok", "mcp"]
    }
  }
}
```

Entrada Streamable HTTP:
```json
{
  "mcp": {
    "parabok": {
      "type": "remote",
      "url": "http://127.0.0.1:6589/mcp",
      "enabled": true
    }
  }
}
```

## 4. Evitando vazamento entre workspaces

O Parabok resolve qual store (`.parabok/graph.sqlite`) ler ou gravar seguindo exatamente esta ordem de precedência:

1. **Argumento explícito `repo`** na chamada de tool (ou `?repo=<caminho-codificado>` nas URIs de resource).
2. **MCP `roots` declarado pelo cliente** (quando aponta para um único repositório sem ambiguidade; atualiza em `notifications/roots/list_changed`).
3. **Variável de ambiente `PARABOK_REPO`.**
4. **Busca ascendente por `.parabok/graph.sqlite`** a partir do diretório de trabalho (`cwd`) do servidor.

### O que NÃO fazer

| Antipadrão | Por que causa vazamento ou quebra isolamento | Faça assim |
| --- | --- | --- |
| Definir `PARABOK_REPO=/path/to/repo-a` numa config **global** ou em `~/.zshrc` / `~/.bashrc` | Força **todos** os projetos a ler e gravar no store do `repo-a` silenciosamente. | Deixe `PARABOK_REPO` fora das configs globais; use config por projeto ou MCP `roots`. |
| Rodar `parabok init` em `$HOME` ou numa pasta pai como `~/projects/` | A busca ascendente encontra o `.parabok/` da pasta pai a partir de qualquer subprojeto sem store próprio, misturando repositórios sem relação. | Rode `parabok init` somente na raiz de cada repositório individual. |
| Compartilhar um único servidor `stdio` global entre vários repos quando o cliente **não** envia `roots` | Chamadas sem `repo` caem no `cwd` de partida do servidor em vez do projeto aberto. | Use config por projeto, passe `repo` explicitamente ou use um harness com suporte a MCP `roots`. |
| Colocar `.parabok/` em pasta sincronizada (iCloud, Dropbox, OneDrive, Google Drive) | Gravações concorrentes entre máquinas misturam ou corrompem o store e disparam avisos `shared_folder`. | Mantenha repositórios e `.parabok/` em disco local. |
| Expor Streamable HTTP em `0.0.0.0` sem autenticação | Expõe stores de hipóteses na rede. | Use `127.0.0.1:6589` localmente; binds não-loopback falham fechados sem `--allow-remote` **e** `--bearer-env <VAR>`. |
| Esperar comandos CLI-only (`tui`, `web`, `serve`, `obsidian`, `mcp`, `setup`) ou `promote --force` no MCP | Eles são bloqueados de propósito no MCP por segurança e isolamento. | Rode visores interativos, setup e overrides `--force` diretamente no terminal humano. |

### Checagem rápida de isolamento entre dois projetos

Dentro de `repo-a` e `repo-b` separadamente:

```bash
parabok doctor
parabok --format text campaign list
```

Confirme que campanhas criadas no `repo-a` nunca aparecem no `repo-b` e que nenhum dos diretórios herda um `.parabok/` de uma pasta pai.

## 5. Assinaturas multi-workspace (`resources/subscribe`)

Quando o cliente anuncia `capabilities.roots`, um único servidor `parabok mcp` monitora cada repositório de forma independente e envia `notifications/resources/updated` somente quando a fronteira daquele repositório muda. O aviso é apenas um sinal — leia `parabok://campaign/<nome>/frontier` (ou `?repo=<caminho-codificado>` em sessões multi-workspace) para obter o estado atual.

## Próximos passos

- Aprenda a usar o Parabok em linguagem natural: **[Boas Práticas e Prompts em Linguagem Natural](best-practices.pt-BR.md)**
- Resolver problemas de ambiente local: **[Guia de Setup e Correções por Plataforma](setup-guide.pt-BR.md)**

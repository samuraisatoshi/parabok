# Guia de Setup e Correções por Plataforma

[English](setup-guide.md) · [Português](setup-guide.pt-BR.md)

Este guia reúne os detalhes de instalação, verificação pós-instalação, compilação a partir do código-fonte e correções para problemas comuns em cada ambiente.

Para uma visão geral funcional do Parabok, volte ao [README](../README.pt-BR.md). Para conectar um agente de código via MCP depois de instalar, siga para o [Guia de MCP e Harnesses](mcp-harnesses.pt-BR.md).

## 1. Verifique a instalação

Execute estes comandos logo após instalar em qualquer plataforma:

```bash
parabok --version
parabok capabilities
parabok assistant --part indice
```

Dentro de uma pasta onde o Parabok já foi inicializado (`parabok init`), rode a checagem de integridade somente leitura:

```bash
parabok doctor
```

Resultado esperado:
- `parabok --version` exibe a versão instalada sem avisos.
- `parabok capabilities` retorna JSON válido com `tools`, `transports` e `features` (`"headless"` aparece em builds sem `web`/`tui`).
- `parabok doctor` verifica a integridade do store sem modificar nenhum arquivo.

## 2. macOS (Apple Silicon e Intel)

### Instalação recomendada (Homebrew)

```bash
brew tap samuraisatoshi/tap
brew install samuraisatoshi/tap/parabok
```

Para atualizar depois:

```bash
brew update && brew upgrade samuraisatoshi/tap/parabok
```

### Correções comuns no macOS

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `parabok: command not found` após instalar com Homebrew | Diretório `bin` do Homebrew fora do `PATH` | Apple Silicon: adicione `eval "$(/opt/homebrew/bin/brew shellenv)"` ao `~/.zprofile`. Intel: `/usr/local/bin`. Abra um novo terminal. |
| `"parabok" cannot be opened because the developer cannot be verified` | Flag de quarentena do Gatekeeper em `.tar.gz` baixado manualmente | Execute `xattr -d com.apple.quarantine "$(command -v parabok)"` (ou prefira instalar via Homebrew). |
| Arquitetura incorreta (`Bad CPU type` ou conflito Rosetta) | Binário Intel em Apple Silicon ou vice-versa | Confira com `file "$(command -v parabok)"` e reinstale o pacote `aarch64-apple-darwin` ou `x86_64-apple-darwin` correspondente. |
| Versão antiga continua rodando após upgrade | Múltiplas instalações (`~/.local/bin`, Homebrew, Conda) | Rode `which -a parabok` e remova a cópia antiga ou ajuste a ordem do `PATH`. |

## 3. Linux (`x86_64`, `aarch64`, Raspberry Pi `armv7`)

### Instalação recomendada sem `sudo` (`install.sh`)

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | bash
```

Por padrão no Linux, o `install.sh` baixa o build estático `musl` **headless** (sem servidor web nem TUI). Para incluir `parabok web` e `parabok tui`:

```bash
curl -fsSL https://github.com/samuraisatoshi/parabok/releases/latest/download/install.sh | \
  bash -s -- --variant full
```

Para conferir manualmente um pacote baixado contra o `SHA256SUMS`:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

### Correções comuns no Linux

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `version 'GLIBC_2.35' not found` | Binário `gnu` em distro antiga (ex.: Debian 11 / Ubuntu 20.04 / CentOS 7) | Reinstale com `--libc musl` (ou use o arquivo `*-unknown-linux-musl*`, que não depende de `glibc`). |
| `parabok: command not found` após `install.sh` | `~/.local/bin` fora do `PATH` | Adicione `export PATH="$HOME/.local/bin:$PATH"` ao `~/.bashrc` ou `~/.zshrc` e recarregue o shell. |
| `parabok web` ou `parabok tui` indisponível | Foi instalado o binário `headless` | Confirme `"headless"` em `parabok capabilities` e reinstale com `--variant full`. |
| Permissão negada ao executar o binário | Extração sem bit de execução | Execute `chmod +x ~/.local/bin/parabok`. |
| Raspberry Pi 32-bit falha ao rodar binário `aarch64` | Sistema 32-bit (`armv7l`) | Use `install.sh` (autodetecta) ou baixe `armv7-unknown-linux-musleabihf`. |

Para contêineres, sidecars Kubernetes e VMs de agentes em nuvem, veja [VMs de Agentes em Nuvem, Contêineres e Raspberry Pi](cloud-agents.md).

## 4. Windows (`x86_64` e `arm64`)

### Instalação recomendada (Scoop)

```powershell
scoop bucket add samuraisatoshi https://github.com/samuraisatoshi/scoop-bucket
scoop install samuraisatoshi/parabok
```

Para atualizar depois:

```powershell
scoop update parabok
```

### Correções comuns no Windows

| Sintoma | Causa | Correção |
| --- | --- | --- |
| Scoop bloqueado por política de execução | Política padrão restrita do PowerShell | Execute `Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser` e tente novamente. |
| `parabok` não reconhecido logo após `scoop install` | Terminal aberto ainda com `PATH` antigo | Feche e reabra o PowerShell / Windows Terminal (ou o terminal integrado do editor). |
| Aviso do SmartScreen / Defender no `.zip` manual | Binário avulso sem assinatura baixado pelo navegador | Clique com o botão direito no `.zip` → **Propriedades** → marque **Desbloquear** antes de extrair, ou instale via Scoop. |
| Diffs inesperados de fim de linha no Git | `core.autocrlf=true` convertendo arquivos LF | Use `git config --global core.autocrlf false` (ou `.gitattributes`) ao comparar hipóteses entre sistemas. |
| Bit executável POSIX não preservado | NTFS não possui bit de execução Unix | Comportamento esperado: no Windows o modo recai em `0o100644`. |

## 5. Conda e Pixi

### Instalação via `prefix.dev` (`samuraisatoshi/tap`)

```bash
conda install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

Ou globalmente com Pixi:

```bash
pixi global install -c https://prefix.dev/samuraisatoshi/tap -c conda-forge parabok
```

<sub>Status no `conda-forge`: [`conda-forge/staged-recipes#36472`](https://github.com/conda-forge/staged-recipes/pull/36472) (*em revisão*). Após o merge, `conda install -c conda-forge parabok` funcionará sem precisar do canal `prefix.dev`.</sub>

### Correções comuns no Conda / Pixi

| Sintoma | Causa | Correção |
| --- | --- | --- |
| Pacote não encontrado no canal | Falta `-c https://prefix.dev/samuraisatoshi/tap` ou cache desatualizado | Informe ambos os canais (`-c https://prefix.dev/samuraisatoshi/tap -c conda-forge`) ou limpe com `conda clean --index-cache`. |
| Binário errado roda dentro do ambiente Conda | Outra instalação (`~/.local/bin` ou Homebrew) está antes no `PATH` | Rode `which -a parabok` (Linux/macOS) ou `where parabok` (Windows) e confirme que o `bin/` ou `Scripts\` do ambiente ativo aparece primeiro. |
| Compilar o pacote `.conda` localmente | Aguardar canal ou testar um alvo específico | Veja as instruções com `rattler-build` em [`addons/conda/README.md`](../addons/conda/README.md). |

## 6. Compilando a partir do código-fonte (Rust)

Requer Rust **1.89 ou superior** (`rustup update stable`):

```bash
git clone https://github.com/samuraisatoshi/parabok.git
cd parabok
# Binário completo (CLI + MCP + TUI + Web)
cargo build --release --locked -p parabok-cli
# Binário headless (apenas CLI + MCP; sem Web nem TUI)
cargo build --release --locked -p parabok-cli --no-default-features
install -m 755 target/release/parabok ~/.local/bin/parabok
```

## 7. Problemas de ambiente em tempo de execução (todas as plataformas)

### Aviso `shared_folder`
Se `.parabok/` estiver dentro de uma pasta sincronizada em nuvem (Dropbox, OneDrive, iCloud Drive, Google Drive) ou compartilhamento de rede (NFS/SMB), todo comando emite o aviso `shared_folder`. Pastas sincronizadas podem corromper gravações concorrentes no SQLite e nos logs de objetos.

**Correção:** mova o repositório para um disco local (por exemplo `~/projects/my-repo`) e mantenha `.parabok/` fora de pastas sincronizadas.

### Erro `store_busy` (timeout de lock)
O Parabok usa trava de arquivo no log local durante gravações. Se outro comando ou um servidor MCP travado segurar o lock além do limite, o comando falha com `store_busy`.

**Correção:** aguarde escritas concorrentes terminarem, verifique se há processos `parabok` antigos em segundo plano e rode `parabok doctor` em seguida.

### Idioma da saída (locale)
As mensagens para pessoas (`--format text` e `parabok assistant`) seguem `LC_ALL`, depois `LC_MESSAGES` e depois `LANG` (com inglês como fallback). Os valores de status no JSON (`on_frontier`, `superseded`, `rejected`, `unmeasured`) nunca mudam com o idioma.

```bash
LC_ALL=en_US.UTF-8 parabok --format text frontier
LC_ALL=pt_BR.UTF-8 parabok --format text frontier
```

## Próximos passos

- Conectar seu agente de código: **[Guia de MCP e Harnesses](mcp-harnesses.pt-BR.md)**
- Usar linguagem natural no dia a dia: **[Boas Práticas e Prompts em Linguagem Natural](best-practices.pt-BR.md)**
- Explorar os casos A/B/C pela CLI: **[Guia Prático de CLI e Casos Resolvidos](walkthrough.pt-BR.md)**

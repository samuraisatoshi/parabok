# Contribuindo com o Parabok

[English](CONTRIBUTING.md)

**Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))** mantém o Parabok.
As mudanças seguem um trem de releases inspirado no desenvolvimento do kernel Linux: `feat/*` e `fix/*` -> `next` -> `rc/vX.Y.Z` -> `main`, com `stable/vX.Y` para releases de correção.
Uma mudança pequena não gera release. Releases são planejadas e promovidas uma vez.

## 1. Topologia de branches

| Camada | Branch | Papel | Pull requests aceitos |
| :--- | :--- | :--- | :--- |
| **Tópico** | `feat/<área>-<tópico>`, `fix/<área>-<defeito>` | Branch curta para um card ou um defeito. | Para `next`. |
| **Backport** | `backport/vX.Y.Z-<área>-<defeito>`, `backport/vX.Y-<área>-<defeito>` | Branch curta que faz cherry-pick de uma correção já em `next`. | Para `rc/vX.Y.Z` ou `stable/vX.Y`. |
| **Integração** | `next` | Janela de merge contínua, como o linux-next. | Features validadas, correções, refatorações, testes e ferramentas. |
| **Release candidate** | `rc/vX.Y.Z` | Congelamento de estabilização de uma release minor ou major (`Z` é 0). | Correções portadas com `Fixes: <sha>`, segurança e documentação. |
| **Mainline** | `main` | Só código lançado. | Um pull request de promoção (`rc/vX.Y.Z -> main`). |
| **Stable** | `stable/vX.Y` | Manutenção de uma linha minor já lançada, criada a partir da tag da release. | Correções portadas, com as mesmas regras de `rc/vX.Y.Z`. |

A área é o crate (`domain`, `store`, `app`, `cli`, `tui`, `text`) ou `ci`, `docs`, `specs`, `release`.

Regras:

1. Rulesets bloqueiam push direto, force-push e exclusão em `main`, `next`, `rc/*` e `stable/*`.
2. Não abra pull requests rotineiros contra `main`.
3. Todo pull request precisa da aprovação do code owner (`.github/CODEOWNERS`, com bypass de pull request para admins em repositórios de mantenedor único) e do check `clippy + test` verde (sem bypass).
4. Pull requests de tópico e de backport entram por squash e a branch é apagada depois do merge. O pull request de promoção para `main` entra com merge commit, e por isso `main` guarda todos os commits lançados. Merge commit também é permitido em `rc/*` e `stable/*`, só para trazer `main` para elas.
5. Tags existem só quando o mantenedor nomeia a versão: `vX.Y.Z` em um commit alcançável a partir de `main` ou de `stable/vX.Y`, e `vX.Y.Z-rcN` em `rc/vX.Y.Z`. O workflow de release recusa qualquer outra tag.
6. Uma tag `vX.Y.Z-rcN` publica um pré-release no GitHub para teste. Ela nunca chega a um canal de pacotes (Homebrew, Scoop).

## 2. Trem de releases

1. **Janela de merge.** Tópicos entram em `next` quando o card cumpre seus critérios de aceite. Toda correção entra primeiro em `next`.
2. **Congelamento.** Quando os cards planejados da release estão em `next`, um pull request para `next` ajusta a versão do pacote para `X.Y.Z` e adiciona `docs/releases/vX.Y.Z.md`. Depois o mantenedor dispara o workflow `release-train`: ele cria `rc/vX.Y.Z` a partir da ponta de `next` e abre o pull request de promoção para `main`.
3. **Estabilização.** Em `rc/vX.Y.Z` entram só correções: regressões (`Fixes: <sha>`), segurança e documentação. Nenhuma feature nova. Uma correção entra primeiro em `next` e depois é portada com `git cherry-pick -x` (seção 4). Nenhuma correção vive só em branch de release.
4. **Candidatos.** Quando o mantenedor dá o comando que o nomeia, `vX.Y.Z-rcN` é marcada na ponta de `rc/vX.Y.Z` e publicada como pré-release.
5. **Promoção.** Quando o checklist da seção 5 passa e o mantenedor aprova, faça o merge do pull request de promoção em `main` com merge commit. Se houver conflito, traga `main` para `rc/vX.Y.Z` por pull request. Nunca reescreva o histórico.
6. **Release.** O mantenedor cria a tag `vX.Y.Z` em `main`. O workflow de release compila os binários e os publica com as notas de `docs/releases/vX.Y.Z.md`.
7. **Release de correção.** Uma release de correção (`Z` maior que 0) nunca sai de `next`, que guarda features ainda não lançadas. Quando for preciso, o mantenedor cria `stable/vX.Y` a partir da tag daquela linha (`git push origin vX.Y.Z:refs/heads/stable/vX.Y`). As correções chegam por backport. Um pull request para a branch ajusta a versão do pacote e adiciona o arquivo de notas; a descrição traz `Release: vX.Y.Z` no lugar de `Fixes:`. Depois o mantenedor cria a tag `vX.Y.Z` na ponta da branch.

## 3. Regras de engenharia

1. Arquitetura hexagonal: o crate de domínio não depende de adaptadores; as interfaces de repositório ficam no domínio; a raiz de composição é a CLI.
2. Nenhum arquivo Rust passa de 540 linhas.
3. Comentários têm no máximo duas linhas. A explicação longa fica num documento referenciado pelo comentário.
4. Os valores de status no JSON continuam `on_frontier`, `superseded`, `rejected` e `unmeasured`.
5. Sem regressões: o teste da sessão documentada (`crates/cli/tests/golden_session.rs`) repete a sessão da documentação contra o transcript golden. Corpos de erro só podem ganhar campos. Uma mudança de comportamento intencional regenera o transcript no mesmo pull request e explica o motivo.

## 4. Como contribuir

1. Crie `feat/<área>-<tópico>` ou `fix/<área>-<defeito>` a partir de `next`.
2. Rode as verificações locais:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

3. Abra o pull request contra `next` e preencha `.github/PULL_REQUEST_TEMPLATE.md`. Uma correção nomeia o commit que ela conserta com `Fixes: <sha>` na descrição.
4. Para portar uma correção que já está em `next`, crie `backport/vX.Y.Z-<área>-<defeito>` a partir de `rc/vX.Y.Z` (ou `backport/vX.Y-<área>-<defeito>` a partir de `stable/vX.Y`) e rode `git cherry-pick -x <sha-da-correção>`. Abra o pull request contra essa branch. A descrição traz `Fixes: <sha>` (o commit que introduziu o defeito) e a linha `(cherry picked from commit <sha-da-correção>)` que o `-x` escreve. Uma correção que não pode existir em `next` traz `Upstream: n/a - <motivo>` no lugar da linha de cherry-pick.

## 5. Checklist de promoção

- Todos os cards planejados para a release estão concluídos.
- `docs/releases/vX.Y.Z.md` existe e descreve a release.
- A versão do pacote é `X.Y.Z` em `rc/vX.Y.Z`.
- O CI está verde em `rc/vX.Y.Z`.
- A sessão documentada roda nos binários Linux e macOS do último pré-release `vX.Y.Z-rcN`.
- Toda correção do candidato remete a um commit de `next`, ou declara `Upstream: n/a - <motivo>`.

## 6. Rulesets do repositório

Aplique ou atualize os rulesets quando a governança de branches mudar:

```sh
./.github/scripts/enable-branch-protection.sh
```

O script ativa o reporte privado de vulnerabilidades e aplica as regras de pull request, CI e code owner em `main`, `next`, `rc/*` e `stable/*`. O repositório permite squash e merge commit; cada ruleset restringe o método por branch: só squash em `next`, squash ou merge em `rc/*` e `stable/*`, e só merge commit em `main`, que não exige histórico linear.

## 7. Licença, atribuição e contribuições assistidas por IA

- **100% Open Source OSI (`AGPL-3.0-only`):** o Parabok é licenciado exclusivamente sob [LICENSE](LICENSE). Forks, versões modificadas, produtos que o incorporem e implantações em rede/SaaS devem permanecer licenciados sob `AGPL-3.0-only` e preservar a atribuição ao projeto original e ao autor conforme [NOTICE](NOTICE).
- **Entrada = Saída (`AGPL-3.0-only`):** contribuidores mantêm seu copyright e submetem contribuições diretamente sob `AGPL-3.0-only` ([LICENSE](LICENSE)) — não há exigência de CLA separado.
- **Assistentes de IA são bem-vindos:** você pode criar, testar e enviar PRs com suas ferramentas ou assistentes de IA preferidos, desde que revise o código, passe nos gates de verificação e tenha o direito legal de contribuir sob `AGPL-3.0-only`.

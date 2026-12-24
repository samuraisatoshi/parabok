# Como usar

Os passos abaixo usam os nomes dos comandos. Uma tentativa é uma hipótese. Uma medição é um ensaio. As tentativas que ninguém superou em todos os números são a fronteira.

1. `parabok context --campaign NOME --view summary` antes de propor, medir ou descartar.
2. Se a campanha não existe: `parabok init --repo .` e `parabok campaign create NOME --metric metrica:higher`.
3. A primeira hipótese é `seed` da pasta que contém os arquivos da hipótese, com `--premise`, `--assumption`, `--intent` e `--agent`.
4. Mudou arquivo: `record`. Sem `--parent`, o pai é a hipótese para a qual o workspace aponta. O `record` passa a apontar o workspace para a hipótese nova, então o `record` seguinte encadeia nela. Dois filhos do seed pedem `--parent` com o id do seed, ou `materialize` do seed numa pasta nova ou vazia antes de cada `record`. Não faça outro `seed`.
5. Há número real da métrica declarada: `score`. Um ensaio incompleto não entra na fronteira.
6. `frontier` mostra o que ainda compete. `why` explica uma hipótese. `recall --query` acha pelo texto da premissa.
7. Duas medidas concretas: `compare`.
8. A hipótese morreu por um motivo conhecido: `reject --reason`. Sem motivo, não rejeite. A leitura já diz que o motivo não foi gravado.
9. A sessão gastou tokens e esse número é conhecido: `spend`. Não estime.
10. Use `promote --dest` para materializar a variante escolhida numa pasta, ou `promote --git` para criar um commit numa worktree Git existente.

Prefixo de identificador: 8 a 64 caracteres hexadecimais, sem ambiguidade (`fetch --variant` exige os 64 caracteres hex completos).

Para outro agente na mesma máquina, o canal é o executável ou `parabok mcp`. A página e o TUI são para a pessoa. Não os substitua por uma leitura direta do banco.

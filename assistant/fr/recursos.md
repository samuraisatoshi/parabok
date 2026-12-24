# Ressources

Une personne qui n'a jamais vu Parabok a besoin d'une phrase avant ces noms. Parabok garde les tentatives qui ne doivent pas devenir des commits. Chaque tentative est l'idée, les fichiers et les nombres. Les tentatives que personne n'a battues sur tous les nombres restent en concurrence. `promote --dest` matérialise les fichiers approuvés dans un dossier ; `--git` crée aussi un commit dans une worktree Git existante. Les noms ci-dessous sont ceux qu'utilisent les commandes et le JSON.

## Ce qu'est une hypothèse

L'identifiant est le hash BLAKE3 des octets canoniques : arbre, parents, arête, prémisse, causes, révision, intention et agent. Le nom de la campagne, la date, les mesures et la dépense de jetons n'entrent pas dans le hash. La même hypothèse est le même nœud.

Arêtes :

- `seed` — la seule origine.
- `mutate` — les fichiers ont changé et la croyance tient. C'est l'arête par défaut de `record`.
- `revert` — le pas revient à une hypothèse antérieure.
- `revise_premise` — la croyance elle-même a changé.
- `synthesize` — deux parents ou plus.

Statut, dans les valeurs JSON :

- `on_frontier` — mesurée, et aucune autre hypothèse ne la dépasse.
- `superseded` — mesurée, et une autre de la frontière est meilleure.
- `rejected` — quelqu'un a enregistré le motif.
- `unmeasured` — il n'y a pas encore d'essai complet pour le schéma de la campagne.

Quitter la frontière n'enregistre pas de rejet. S'il n'y a pas de motif, la lecture indique que le motif n'a pas été enregistré (pour `superseded`, elle nomme aussi le gagnant et la métrique ; pour `unmeasured`, aucun gagnant n'est indiqué). En fr cette phrase est `Le motif n'a pas été enregistré.`

Le texte qu'une personne voit suit la langue de l'ordinateur (`LC_ALL`, puis `LC_MESSAGES`, puis `LANG`). Les quatre valeurs JSON ci-dessus ne changent pas. L'agent lit le champ `status`, pas la phrase traduite.

## Où sont les fichiers

Le store est `.parabok/` dans le répertoire de `--repo` : journal en ajout seulement, pack et SQLite. Le dossier semé garde `.parabok-workspace` et `.parabok-index`.

Gardez `.parabok/` sur un disque local. Un store sur un dossier réseau, ou dans Dropbox, OneDrive, iCloud Drive ou un dossier synchronisé semblable, fait ajouter à chaque commande sous `--format json` un élément dans `warnings` avec `code` `shared_folder` (un résultat en liste garde sa forme et l'avertissement va sur stderr ; `--format text` affiche l'avertissement sur stdout). Les processus d'une machine prennent un verrou de fichier sur le journal d'objets et attendent un temps borné, puis échouent avec `store_busy`.

Le parcours ne lit pas `.gitignore`. Il saute `.git`, `.parabok`, `target`, `node_modules`, `.build` et `DerivedData`. Un `.parabokignore` à la racine du dossier semé liste des préfixes relatifs ; ce fichier, `.parabok-workspace` et `.parabok-index` n'entrent pas dans le hash. Un symlink pendant le parcours est une erreur. Évitez les hardlinks entre arbres (le parcours ne les détecte pas).

## Commandes

`--repo` pointe le store. `--format` est `json` (par défaut) ou `text`.

Lecture, avant d'agir :

- `context` — carte de la campagne : problème, causes, agents, interactions, jetons, âge et ramifications. `--view summary` est la première lecture : frontière, impasses, ce qui manque de mesure, ids courts. `--view tree` est une table de toutes les hypothèses. `--view full` est la carte entière et elle est grande (en CLI le défaut est `full` ; en MCP `context` le défaut est `summary`). Une table donne `cols` une fois et un tableau par ligne ; `n` est sa vraie longueur et `omitted` les lignes coupées (`--limit`, `--depth` pour tree, `--ids full` pour des ids de 64 hex).
- `guide` — les commandes plus la carte du dépôt ouvert.
- `frontier` — ce qui est encore en concurrence.
- `why` — une hypothèse : cause, mesure, qui l'a dépassée, parents et enfants. Accepte plusieurs ids et liste les promotions de chacun.
- `recall` — recherche par la prémisse via SQLite FTS5 (`unicode61`). Renvoie le statut et le parent. Les accents latins sont normalisés ; le tonos grec est comparé littéralement.
- `compare` — deux hypothèses mesurées : laquelle reste et quels fichiers ont changé.
- `file-diff` — le texte d'un chemin entre deux hypothèses.
- `status` — le dossier de travail contre l'hypothèse matérialisée.
- `backtrack` — retour à un parent.

Écriture :

- `init` — crée le store.
- `campaign create NOM --metric nom:higher|lower` — le schéma. Il peut y avoir plus d'une métrique.
- `seed` — la première hypothèse de la campagne. Une seconde origine est refusée. Le chemin suivant est `record`.
- `record` — le dossier a changé. Sans `--parent`, le parent est l'hypothèse du workspace, et le workspace désigne ensuite la nouvelle hypothèse. Arête par défaut : `mutate` (`synthesize` exige au moins deux `--parent` ; `revise_premise` accepte `--revises`, avec le premier parent par défaut). Chaque écriture (`record`, `score`, `reject`) répond avec `status` et `next` : un tableau JSON contenant l'étape suivante (vide si aucune), par exemple `[{"do":"score","variant":ID,"metrics":[...]}]` ou `[{"do":"record","parent":ID}]`. `score` dit aussi `entered` (la frontière contient maintenant cette hypothèse) et `beat` (les ids qu'elle a fait sortir de la frontière). Suivez `next` au lieu de relire la campagne ; un `score` rejoué ne signale aucun changement.
- `score --key CLE --metric nom=nombre` — ajoute un essai sur la même variante. L'identifiant ne change pas. Il n'efface pas les précédents. `--key` est obligatoire sans `--from-trace` (1 à 128 caractères parmi `A-Za-z0-9._:-`). La même clé avec les mêmes nombres répond `duplicate: true` et n'écrit rien. La même clé avec d'autres nombres échoue avec `idempotency_conflict`. `score --from-trace FICHIER` (ou `-` pour stdin) lit un fichier `tlcrs.trace.v1` écrit par `tlc-rs --tlcrs-trace-json=FICHIER` et en déduit `violations` (0 ou 1), `proof` (0 ou 1), `dead_actions` et `states` ; il garde celles que la campagne déclare et peut se combiner avec `--metric` pour le reste. Sans `--key`, la clé est `tlc:` plus un hachage du verdict, donc lire deux fois le même résultat donne `duplicate`. Une exécution qui n'a pas tranché l'affirmation (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) est refusée avec `context.field`. Parabok n'exécute jamais tlc-rs.
- `reject --reason "..."` — acte explicite. Le motif reste dans le graphe.
- `spend --tokens N` — livre à part. Il n'entre pas dans le hash, ce n'est pas une métrique et il ne verrouille pas `record`. Zéro jeton est refusé.
- `materialize` — copie l'hypothèse dans un dossier.
- `promote` — `--dest` matérialise la variante gagnante dans un dossier ; `--git` exige une worktree Git et crée un commit. Aucun mode ne fait de merge ni ne supprime les chemins absents de la variante. Seule une variante sur la frontière est promue ; toute autre reçoit `not_on_frontier`, avec son statut et les ids de la frontière. `--force --reason <texte>` est une dérogation humaine que la politique de `PARABOK_FORCE_PROMOTE` (`deny` par défaut, `tty`, `allow`) peut refuser avec `force_denied` ; le `promote` du MCP n'a pas de force. Répéter un promote vers la même destination renvoie `already_promoted`.
- `pack` — compacte les blobs froids. Il ne change pas la lecture de status ni de record.

Visualiseurs, tous appellent l'exécutable :

- `web` — page sur `127.0.0.1:9420`.
- `tui` — terminal.
- `mcp` — serveur stdio. Il n'ouvre pas SQLite. Chaque outil réexécute le binaire. Les outils sont les commandes de l'agent ; `tui`, `web`, `serve`, `obsidian`, `mcp` et `setup` ne sont pas listés et refusent. Tout schéma d'entrée est fermé : un champ inconnu, un mauvais type ou une valeur hors des choix échoue avec `invalid_arguments` et `context.field`, jamais avec du texte de ligne de commande. Le résultat arrive en texte et en `structuredContent` (un tableau est `{"items": [...]}`) ; les outils de lecture publient un `outputSchema`. Le prompt `research_loop` (`prompts/list`, `prompts/get`, argument facultatif `campaign`) lance la boucle : son texte est composé des documents `como-usar` et `boas-praticas` de ce contrat, dans la langue de l'ordinateur. La ressource `parabok://campaign/<nom>/frontier` (`resources/list`, `resources/read`) est la frontière d'une campagne, dans le dépôt trouvé depuis le dossier du serveur. `resources/subscribe` fait envoyer `notifications/resources/updated` dans les 2 secondes suivant un changement de cette frontière, et rien si elle reste identique. L'avis est un indice : lisez la ressource, ou appelez `frontier`, pour connaître la vérité (`resources/unsubscribe` arrête les avis). Le contrat est aussi exposé à `parabok://contract` et `parabok://contract/{part}` (`resources/list`, `resources/templates/list`, `resources/read`).
- `setup <runner>` — `claude-code` écrit `.mcp.json`, `opencode` écrit `opencode.json`, `antigravity` écrit `.agents/plugins/parabok/mcp_config.json`, toujours dans le dossier du projet (`--dir`). Il lance la commande qu'il va écrire (`--command`, `parabok` par défaut), demande la liste des outils et le prompt `research_loop`, et n'écrit que s'ils répondent. Les autres entrées restent ; un fichier qui n'est pas du JSON pur est refusé et laissé intact. `--dry-run` n'écrit rien. Une personne l'exécute ; ce n'est pas un outil MCP.
- `obsidian` — installe le visualiseur dans le vault. La commande dans Obsidian est Open Parabok.

Distant : `serve`, `push`, `fetch`. Le distant ne fait ni checkout ni merge. Il ne renvoie pas un objet que l'autre côté a déjà.

## Frontière

Entrent toutes les mesures complètes que personne ne dépasse. Deux mesures incomparables de la même hypothèse restent toutes les deux. Une mesure strictement pire quitte la frontière et reste dans l'historique. Ne mélangez pas une métrique d'un essai avec celle d'un autre. Une hypothèse rejetée reste dehors. Deux hypothèses incomparables restent toutes les deux. Ne fusionnez pas la campagne pour forcer un vainqueur.

# Middelen

Iemand die Parabok nog nooit zag, heeft één zin nodig vóór deze namen. Parabok bewaart de pogingen die geen commit mogen worden. Elke poging is het idee, de bestanden en de getallen. De pogingen die niemand op elk getal heeft verslagen, dingen nog mee. `promote --dest` materialiseert de goedgekeurde bestanden in een map; `--git` maakt ook een commit in een bestaande Git-worktree. De namen hieronder zijn die van de commando's en de JSON.

## Wat een hypothese is

De identificatie is de BLAKE3-hash van de canonieke bytes: boom, ouders, kant, premisse, oorzaken, herziening, bedoeling en agent. De campagnenaam, de datum, de metingen en het tokenverbruik gaan niet in de hash. Dezelfde hypothese is dezelfde knoop.

Kanten:

- `seed` — de enige oorsprong.
- `mutate` — de bestanden veranderden en de overtuiging blijft. Dit is de standaardkant van `record`.
- `revert` — de stap gaat terug naar een eerdere hypothese.
- `revise_premise` — de overtuiging zelf veranderde.
- `synthesize` — twee of meer ouders.

Status, als JSON-waarden:

- `on_frontier` — gemeten, en geen andere hypothese overtreft haar.
- `superseded` — gemeten, en een andere op de grens is beter.
- `rejected` — iemand legde het motief vast.
- `unmeasured` — er is nog geen volledige proef voor het schema van de campagne.

De grens verlaten legt geen afwijzing vast. Als er geen motief is, meldt de lezing dat het motief niet is vastgelegd (bij `superseded` noemt ze ook wie won en de maat; bij `unmeasured` is er geen winnaar). In nl is die zin `Het motief is niet vastgelegd.`

De tekst die een persoon ziet volgt de taal van de computer (`LC_ALL`, dan `LC_MESSAGES`, dan `LANG`). De vier JSON-waarden hierboven veranderen niet. Een agent leest het veld `status`, niet de vertaalde zin.

## Waar de bestanden staan

De store is `.parabok/` in de map van `--repo`: een log die alleen groeit, een pack en SQLite. De gezaaide map houdt `.parabok-workspace` en `.parabok-index`.

Houd `.parabok/` op een lokale schijf. Een store op een netwerkmap, of in Dropbox, OneDrive, iCloud Drive of een vergelijkbare gesynchroniseerde map, laat elk commando onder `--format json` een item in `warnings` toevoegen met `code` `shared_folder` (een lijstresultaat behoudt zijn vorm en de waarschuwing gaat naar stderr; `--format text` print de waarschuwing naar stdout). Processen op één machine nemen een bestandsvergrendeling op het objectlog en wachten een begrensde tijd, en falen dan met `store_busy`.

De scan leest `.gitignore` niet. Hij slaat `.git`, `.parabok`, `target`, `node_modules`, `.build` en `DerivedData` over. Een `.parabokignore` in de wortel van de gezaaide map noemt relatieve prefixen; dat bestand, `.parabok-workspace` en `.parabok-index` gaan niet in de hash. Een symlink tijdens de scan is een fout. Vermijd hardlinks tussen bomen (de scan detecteert ze niet).

## Commando's

`--repo` wijst de store aan. `--format` is `json` (standaard) of `text`.

Lezen, vóór het handelen:

- `context` — kaart van de campagne: probleem, oorzaken, agents, interacties, tokens, leeftijd en vertakkingen. `--view summary` is de eerste lezing: grens, doodlopende wegen, wat nog een meting mist, korte ids. `--view tree` is één tabel met alle hypothesen. `--view full` is de hele kaart en is groot (CLI-standaard is `full`; MCP `context` heeft standaard `summary`). Een tabel geeft `cols` één keer en één array per rij; `n` is de echte lengte en `omitted` de weggelaten rijen (`--limit`, `--depth` bij tree, `--ids full` voor ids van 64 hex).
- `guide` — de commando's plus de kaart van de open repository.
- `frontier` — wat nog meedingt.
- `why` — één hypothese: oorzaak, meting, wie haar overtrof, ouders en kinderen. Accepteert meerdere ids en toont de promoties van elk.
- `recall` — zoeken op de premisse via SQLite FTS5 (`unicode61`). Geeft status en ouder terug. Latijnse accenten worden genormaliseerd; Griekse tonos wordt letterlijk vergeleken.
- `compare` — twee gemeten hypothesen: welke blijft en welke bestanden veranderden.
- `file-diff` — de tekst van één pad tussen twee hypothesen.
- `status` — de werkmap tegen de gematerialiseerde hypothese.
- `backtrack` — terug naar een ouder.

Schrijven:

- `init` — maakt de store.
- `campaign create NAAM --metric naam:higher|lower` — het schema. Er kan meer dan één maat zijn.
- `seed` — de eerste hypothese van de campagne. Een tweede oorsprong wordt geweigerd. Het volgende pad is `record`.
- `record` — de map veranderde. Zonder `--parent` is de ouder de hypothese van de workspace, en de workspace wijst daarna naar de nieuwe hypothese. Standaardkant: `mutate` (`synthesize` vereist twee of meer `--parent`; `revise_premise` accepteert `--revises`, standaard de eerste ouder). Elke schrijfopdracht (`record`, `score`, `reject`) antwoordt met `status` en met `next`: een JSON-array met de volgende stap (leeg als er geen is), bijvoorbeeld `[{"do":"score","variant":ID,"metrics":[...]}]` of `[{"do":"record","parent":ID}]`. `score` meldt ook `entered` (de grens bevat nu deze hypothese) en `beat` (de ids die van de grens zijn gedrukt). Volg `next` in plaats van de campagne opnieuw te lezen; een herhaalde `score` meldt geen verandering.
- `score --key SLEUTEL --metric naam=getal` — voegt een proef toe aan dezelfde variant. De identificatie verandert niet. Hij wist de eerdere niet. `--key` is verplicht zonder `--from-trace` (1 tot 128 tekens uit `A-Za-z0-9._:-`). Dezelfde sleutel met dezelfde getallen antwoordt `duplicate: true` en schrijft niets. Dezelfde sleutel met andere getallen faalt met `idempotency_conflict`. `score --from-trace BESTAND` (of `-` voor stdin) leest een `tlcrs.trace.v1`-bestand dat `tlc-rs --tlcrs-trace-json=BESTAND` schreef en leidt `violations` (0 of 1), `proof` (0 of 1), `dead_actions` en `states` af; het bewaart wat de campagne declareert en kan met `--metric` worden gecombineerd voor de rest. Zonder `--key` is de sleutel `tlc:` plus een hash van het oordeel, dus hetzelfde resultaat twee keer lezen geeft `duplicate`. Een run die de bewering niet besliste (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) wordt geweigerd met `context.field`. Parabok voert tlc-rs nooit uit.
- `reject --reason "..."` — een expliciete daad. Het motief blijft in de graaf.
- `spend --tokens N` — een apart boek. Het gaat niet in de hash, het is geen maat en het vergrendelt `record` niet. Nul tokens wordt geweigerd.
- `materialize` — kopieert de hypothese naar een map.
- `promote` — `--dest` materialiseert de winnende variant in een map; `--git` vereist een Git-worktree en maakt een commit. Geen van beide modi doet een merge of verwijdert doelpaden die in de variant ontbreken. Alleen een variant op de grens wordt gepromoveerd; elke andere krijgt `not_on_frontier`, met haar status en de ids van de grens. `--force --reason <tekst>` is een menselijke uitzondering die het beleid in `PARABOK_FORCE_PROMOTE` (standaard `deny`, `tty`, `allow`) kan weigeren met `force_denied`; de MCP-`promote` heeft geen force. Dezelfde promote naar dezelfde bestemming herhalen geeft `already_promoted`.
- `pack` — verdicht koude blobs. Hij verandert de lezing van status en record niet.

Viewers, allemaal roepen ze het uitvoerbare bestand aan:

- `web` — pagina op `127.0.0.1:9420`.
- `tui` — terminal.
- `mcp` — stdio-server. Hij opent SQLite niet. Elk gereedschap voert het binaire bestand opnieuw uit. De gereedschappen zijn de commando's van de agent; `tui`, `web`, `serve`, `obsidian`, `mcp` en `setup` staan niet in de lijst en worden geweigerd. Elk invoerschema is gesloten: een onbekend veld, een verkeerd type of een waarde buiten de keuzes faalt met `invalid_arguments` en `context.field`, nooit met tekst van de opdrachtregel. Het resultaat komt als tekst en als `structuredContent` (een array is `{"items": [...]}`); de leesgereedschappen publiceren een `outputSchema`. De prompt `research_loop` (`prompts/list`, `prompts/get`, optioneel argument `campaign`) start de lus: de tekst bestaat uit de documenten `como-usar` en `boas-praticas` van dit contract, in de taal van de computer. De resource `parabok://campaign/<naam>/frontier` (`resources/list`, `resources/read`) is de grens van één campagne, in de repository die vanuit de map van de server wordt gevonden. `resources/subscribe` laat de server binnen 2 seconden na een wijziging van die grens `notifications/resources/updated` sturen, en niets als ze gelijk blijft (`resources/unsubscribe` stopt dit). De melding is een hint: lees de resource, of roep `frontier` aan, voor de waarheid. Het contract zelf is beschikbaar via `parabok://contract` en `parabok://contract/{part}` (`resources/list`, `resources/templates/list`, `resources/read`).
- `setup <runner>` — `claude-code` schrijft `.mcp.json`, `opencode` schrijft `opencode.json`, `antigravity` schrijft `.agents/plugins/parabok/mcp_config.json`, steeds in de projectmap (`--dir`). Het start het commando dat het gaat schrijven (`--command`, standaard `parabok`), vraagt de lijst met gereedschappen en de prompt `research_loop`, en schrijft alleen als ze antwoorden. Andere items blijven staan; een bestand dat geen gewone JSON is, wordt geweigerd en blijft ongemoeid. `--dry-run` schrijft niets. Een persoon voert het uit; het is geen MCP-gereedschap.
- `obsidian` — installeert de viewer in de vault. Het commando in Obsidian is Open Parabok.

Remote: `serve`, `push`, `fetch`. De remote doet geen checkout en geen merge. Hij stuurt een object niet opnieuw als de andere kant het al heeft.

## Grens

Elke volledige meting die niemand overtreft komt erin. Twee onvergelijkbare metingen van dezelfde hypothese blijven allebei. Een strikt slechtere meting verlaat de grens en blijft in de geschiedenis. Meng geen maat van de ene proef met een maat van een andere. Een afgewezen hypothese blijft erbuiten. Twee onvergelijkbare hypothesen blijven allebei. Voeg de campagne niet samen om een winnaar te forceren.

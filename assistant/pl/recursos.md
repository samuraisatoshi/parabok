# Zasoby

Osoba, która nigdy nie widziała Parabok, potrzebuje jednego zdania przed tymi nazwami. Parabok trzyma próby, które nie powinny stać się commitami. Każda próba to pomysł, pliki i liczby. Próby, których nikt nie pokonał na każdej liczbie, wciąż konkurują. `promote --dest` materializuje zatwierdzone pliki w katalogu; `--git` tworzy też commit w istniejącym drzewie roboczym Gita. Nazwy poniżej to te, których używają polecenia i JSON.

## Czym jest hipoteza

Identyfikator to hash BLAKE3 bajtów kanonicznych: drzewo, rodzice, krawędź, przesłanka, przyczyny, rewizja, intencja i agent. Nazwa kampanii, data, pomiary i wydatek tokenów nie wchodzą do hasha. Ta sama hipoteza jest tym samym węzłem.

Krawędzie:

- `seed` — jedyne pochodzenie.
- `mutate` — pliki się zmieniły, a przekonanie zostaje. To domyślna krawędź `record`.
- `revert` — krok wraca do wcześniejszej hipotezy.
- `revise_premise` — zmieniło się samo przekonanie.
- `synthesize` — dwoje lub więcej rodziców.

Status, jako wartości JSON:

- `on_frontier` — zmierzona i żadna inna hipoteza jej nie przewyższa.
- `superseded` — zmierzona, a inna na granicy jest lepsza.
- `rejected` — ktoś zapisał motyw.
- `unmeasured` — nie ma jeszcze pełnej próby dla schematu kampanii.

Zejście z granicy nie zapisuje odrzucenia. Gdy nie ma motywu, odczyt podaje, że motyw nie został zapisany (dla `superseded` wymienia też zwycięzcę i miarę; dla `unmeasured` nie ma zwycięzcy). Po polsku to zdanie brzmi `Motyw nie został zapisany.`

Tekst, który widzi człowiek, idzie za językiem komputera (`LC_ALL`, potem `LC_MESSAGES`, potem `LANG`). Cztery wartości JSON powyżej się nie zmieniają. Agent czyta pole `status`, nie przetłumaczone zdanie.

## Gdzie leżą pliki

Magazyn to `.parabok/` w katalogu `--repo`: dziennik tylko dopisywany, pack i SQLite. Zasiany folder trzyma `.parabok-workspace` i `.parabok-index`.

Trzymaj `.parabok/` na dysku lokalnym. Store w folderze sieciowym albo w Dropbox, OneDrive, iCloud Drive lub podobnym folderze synchronizowanym sprawia, że każde polecenie w `--format json` dodaje element do `warnings` z `code` `shared_folder` (wynik w postaci listy zachowuje kształt, a ostrzeżenie idzie na stderr; `--format text` wypisuje ostrzeżenie na stdout). Procesy na jednej maszynie biorą blokadę pliku na logu obiektów i czekają ograniczony czas, potem kończą się błędem `store_busy`.

Skan nie czyta `.gitignore`. Pomija `.git`, `.parabok`, `target`, `node_modules`, `.build` i `DerivedData`. `.parabokignore` w katalogu głównym zasianego folderu wymienia względne prefiksy; ten plik, `.parabok-workspace` i `.parabok-index` nie wchodzą do hasha. Symlink podczas skanu jest błędem. Unikaj hardlinków między drzewami (skan ich nie wykrywa).

## Polecenia

`--repo` wskazuje magazyn. `--format` to `json` (domyślnie) albo `text`.

Odczyt, zanim coś zrobisz:

- `context` — mapa kampanii: problem, przyczyny, agenci, interakcje, tokeny, wiek i rozgałęzienia. `--view summary` to pierwszy odczyt: front, ślepe uliczki, co czeka na pomiar, krótkie id. `--view tree` to jedna tabela wszystkich hipotez. `--view full` to cała mapa i jest duża (w CLI domyślnie `full`; w MCP `context` domyślnie `summary`). Tabela podaje `cols` raz i jedną tablicę na wiersz; `n` to prawdziwa długość, a `omitted` to ucięte wiersze (`--limit`, `--depth` przy tree, `--ids full` dla id 64 hex).
- `guide` — polecenia oraz mapa otwartego repozytorium.
- `frontier` — co wciąż konkuruje.
- `why` — jedna hipoteza: przyczyna, pomiar, kto ją pokonał, rodzice i dzieci. Przyjmuje kilka identyfikatorów i wypisuje promocje każdego.
- `recall` — szukanie po przesłance przez SQLite FTS5 (`unicode61`). Zwraca status i rodzica. Łacińskie znaki diakrytyczne są normalizowane; grecki tonos dopasowywany jest dosłownie.
- `compare` — dwie zmierzone hipotezy: która zostaje i które pliki się zmieniły.
- `file-diff` — tekst jednej ścieżki między dwiema hipotezami.
- `status` — folder roboczy wobec zmaterializowanej hipotezy.
- `backtrack` — powrót do rodzica.

Zapis:

- `init` — tworzy magazyn.
- `campaign create NAZWA --metric nazwa:higher|lower` — schemat. Miar może być więcej niż jedna.
- `seed` — pierwsza hipoteza kampanii. Drugie pochodzenie jest odrzucane. Następną drogą jest `record`.
- `record` — folder się zmienił. Bez `--parent` rodzicem jest hipoteza wskazywana przez workspace, a workspace wskazuje potem nową hipotezę. Domyślna krawędź: `mutate` (`synthesize` wymaga co najmniej dwóch `--parent`; `revise_premise` przyjmuje `--revises`, domyślnie pierwszego rodzica). Każdy zapis (`record`, `score`, `reject`) odpowiada polem `status` i polem `next`: tablicą JSON z kolejnym krokiem (pusta, gdy brak), np. `[{"do":"score","variant":ID,"metrics":[...]}]` albo `[{"do":"record","parent":ID}]`. `score` podaje też `entered` (granica zawiera teraz tę hipotezę) i `beat` (id, które wypchnęła z granicy). Idź za `next` zamiast czytać kampanię od nowa; powtórzony `score` nie zgłasza zmian.
- `score --key KLUCZ --metric nazwa=liczba` — dopisuje próbę do tej samej hipotezy. Identyfikator się nie zmienia. Nie kasuje wcześniejszych. `--key` jest wymagany bez `--from-trace` (od 1 do 128 znaków z `A-Za-z0-9._:-`). Ten sam klucz z tymi samymi liczbami odpowiada `duplicate: true` i niczego nie zapisuje. Ten sam klucz z innymi liczbami kończy się błędem `idempotency_conflict`. `score --from-trace PLIK` (lub `-` dla stdin) czyta plik `tlcrs.trace.v1` zapisany przez `tlc-rs --tlcrs-trace-json=PLIK` i wyprowadza `violations` (0 lub 1), `proof` (0 lub 1), `dead_actions` i `states`; zachowuje te, które kampania deklaruje, i można go łączyć z `--metric` dla reszty. Bez `--key` kluczem jest `tlc:` plus hash werdyktu, więc dwukrotne wczytanie tego samego wyniku daje `duplicate`. Przebieg, który nie rozstrzygnął twierdzenia (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`), jest odrzucany z `context.field`. Parabok nigdy nie uruchamia tlc-rs.
- `reject --reason "..."` — jawny czyn. Motyw zostaje w grafie.
- `spend --tokens N` — osobna księga. Nie wchodzi do hasha, nie jest miarą i nie blokuje `record`. Zero tokenów jest odrzucane.
- `materialize` — kopiuje hipotezę do folderu.
- `promote` — `--dest` materializuje zwycięski wariant w katalogu; `--git` wymaga drzewa roboczego Gita i tworzy commit. Żaden tryb nie robi merge ani nie usuwa z miejsca docelowego ścieżek nieobecnych w wariancie. Promowany jest tylko wariant na froncie; każdy inny dostaje `not_on_frontier`, ze swoim statusem i identyfikatorami frontu. `--force --reason <tekst>` to ludzkie obejście, które polityka w `PARABOK_FORCE_PROMOTE` (domyślnie `deny`, `tty`, `allow`) może odrzucić z `force_denied`; `promote` w MCP nie ma force. Powtórzenie promote do tego samego celu zwraca `already_promoted`.
- `pack` — zagęszcza zimne bloby. Nie zmienia odczytu status ani record.

Podglądy, wszystkie wołają program:

- `web` — strona pod `127.0.0.1:9420`.
- `tui` — terminal.
- `mcp` — serwer MCP na stdio lub Streamable HTTP (`--http <bind>`, `POST/GET/DELETE /mcp`, `/healthz`, opcjonalnie `--bearer-env` i `--allow-remote`); wykonuje narzędzia in-process i obsługuje wiele przestrzeni roboczych przez `roots/list`, `?repo=<urlencoded>` i `PARABOK_REPO`. Udostępnia także `capabilities`, `doctor`, `export` (JSON/TSV, tagi `--ref klucz=wartosc`), `parabok://contract` oraz `parabok://contract/{part}`.
- `setup <runner>` — konfiguruje `claude-code`, `opencode`, `antigravity`, `cursor`, `grok`, `codex` lub `all` z `--transport stdio|http` i `--url` (`--dry-run` nic nie zapisuje; tylko CLI).
- `obsidian` — instaluje podgląd w vault. Polecenie w Obsidian to Open Parabok.

Zdalnie: `serve`, `push`, `fetch`. Strona zdalna nie robi checkoutu ani merge. Nie wysyła ponownie obiektu, który druga strona już ma.

## Granica

Wchodzi każdy pełny pomiar, którego nikt nie przewyższa. Dwa nieporównywalne pomiary tej samej hipotezy zostają oba. Pomiar ściśle gorszy schodzi z granicy i zostaje w historii. Nie mieszaj miary jednej próby z miarą innej. Odrzucona hipoteza zostaje na zewnątrz. Dwie nieporównywalne hipotezy zostają obie. Nie scalaj kampanii, żeby wymusić zwycięzcę.

# Jak używać

Kroki poniżej używają nazw poleceń. Próba to hipoteza. Pomiar to próba pomiarowa (`trial`). Próby, których nikt nie pokonał na każdej liczbie, tworzą granicę.

1. `parabok context --campaign NAZWA --view summary` zanim zaproponujesz, zmierzysz albo odrzucisz.
2. Jeśli kampanii nie ma: `parabok init --repo .` i `parabok campaign create NAZWA --metric miara:higher`.
3. Pierwsza hipoteza to `seed` folderu z plikami hipotezy, z `--premise`, `--assumption`, `--intent` i `--agent`.
4. Plik się zmienił: `record`. Bez `--parent` rodzicem jest hipoteza, na którą wskazuje workspace. `record` wskazuje potem workspace na nową hipotezę, więc następny `record` łączy się z nią. Dwoje dzieci seeda wymaga `--parent` z id seeda albo `materialize` seeda do nowego lub pustego folderu przed każdym `record`. Nie rób drugiego `seed`.
5. Jest prawdziwa liczba zadeklarowanej miary: `score`. Niepełna próba nie wchodzi na granicę.
6. `frontier` pokazuje, co wciąż konkuruje. `why` wyjaśnia jedną hipotezę. `recall --query` znajduje ją po tekście przesłanki.
7. Dwa konkretne pomiary: `compare`.
8. Hipoteza umarła ze znanego motywu: `reject --reason`. Bez motywu nie odrzucaj. Odczyt już mówi, że motyw nie został zapisany.
9. Sesja zużyła tokeny i ta liczba jest znana: `spend`. Nie szacuj.
10. Użyj `promote --dest`, aby zmaterializować wybrany wariant w katalogu, albo `promote --git`, aby utworzyć commit w istniejącym drzewie roboczym Gita.

Przedrostek identyfikatora: od 8 do 64 znaków szesnastkowych, bez niejednoznaczności (`fetch --variant` wymaga pełnego 64-znakowego hasha hex).

Dla innego agenta na tej samej maszynie kanałem jest program albo `parabok mcp`. Strona i TUI są dla człowieka. Nie zastępuj ich bezpośrednim odczytem bazy.

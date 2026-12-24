# Przykłady

Każdy blok poniżej to jedno pytanie z więcej niż jedną wersją. Liczby są pomiarami. Git dostaje tylko wersję, którą osoba zatwierdza.

## Otwarcie kampanii

```text
parabok init --repo .
parabok campaign create szukanie --metric tests_passed:higher --metric latency_ms:lower
parabok seed --repo . --campaign szukanie --path ./hipoteza --premise "cache mieści się na dysku" --assumption "dysk jest lokalny" --intent "mniej odczytów" --agent researcher
```

JSON z seed podaje wariant, drzewo, ile plików weszło i które ważyły więcej.

## Następna hipoteza

```text
parabok record --repo . --workspace ./hipoteza --parent PREFIKS_RODZICA --premise "indeks jest drzewem" --assumption "klucze są posortowane" --intent "krótsze szukanie" --agent researcher --edge mutate
parabok score --repo . --key first-run --variant PREFIKS_WARIANTU --metric tests_passed=16 --metric latency_ms=4
```

## Zobaczyć, co wciąż konkuruje

```text
parabok context --repo . --campaign szukanie --view summary
parabok frontier --repo . --campaign szukanie
parabok why --repo . PREFIKS
parabok recall --repo . --campaign szukanie --query "drzewem"
parabok compare --repo . PREFIKS_A PREFIKS_B
```

`why` pokonanej hipotezy, bez `reject`, podaje, kto wygrał, miarę i mówi, że motyw nie został zapisany.

## Wiele pomiarów tej samej hipotezy

```text
parabok score --repo . --key try-1 --variant PREFIKS --metric tests_passed=10 --metric latency_ms=10
parabok score --repo . --key try-2 --variant PREFIKS --metric tests_passed=1 --metric latency_ms=1
parabok score --repo . --key try-3 --variant PREFIKS --metric tests_passed=0 --metric latency_ms=20
```

Dwa pierwsze są nieporównywalne i zostają na granicy. Trzeci jest gorszy w obu miarach, schodzi z granicy i zostaje w `why`. Każdy pomiar ma własny klucz. Powtórzenie wywołania z tym samym kluczem i tymi samymi liczbami niczego nowego nie zapisuje.

## Zamknięcie z zamiarem

```text
parabok reject --repo . --variant PREFIKS --reason "unieważnianie cache pęka przy równoległym zapisie"
parabok spend --repo . --campaign szukanie --tokens 15000 --note "sesja hipotezy" --agent researcher
```

## Śmieci poza drzewem

W zasianym folderze, `.parabokignore`:

```text
# raport
lab/reports
```

Dwa klony z tym samym plikiem pomijają te same ścieżki. Usunięcie pliku pozwala `lab/reports` wrócić przy następnym skanie. Już zapisane hipotezy nie są przepisywane.

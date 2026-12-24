# Примеры

Каждый блок ниже — один вопрос с более чем одной попыткой. Числа — это измерения. Git получает только попытку, которую человек одобрил.

## Открыть кампанию

```text
parabok init --repo .
parabok campaign create poisk --metric tests_passed:higher --metric latency_ms:lower
parabok seed --repo . --campaign poisk --path ./gipoteza --premise "кеш помещается на диск" --assumption "диск локальный" --intent "меньше чтений" --agent researcher
```

JSON команды seed возвращает вариант, дерево, сколько файлов вошло и какие весили больше.

## Следующая гипотеза

```text
parabok record --repo . --workspace ./gipoteza --parent PARENT_PREFIX --premise "индекс — это дерево" --assumption "ключи отсортированы" --intent "более короткий поиск" --agent researcher --edge mutate
parabok score --repo . --key first-run --variant VARIANT_PREFIX --metric tests_passed=16 --metric latency_ms=4
```

## Увидеть, что ещё соревнуется

```text
parabok context --repo . --campaign poisk --view summary
parabok frontier --repo . --campaign poisk
parabok why --repo . PREFIKS
parabok recall --repo . --campaign poisk --query "дерево"
parabok compare --repo . PREFIKS_A PREFIKS_B
```

`why` превзойдённой гипотезы без `reject` называет, кто победил, меру и говорит, что мотив не записан.

## Несколько измерений одной гипотезы

```text
parabok score --repo . --key try-1 --variant PREFIKS --metric tests_passed=10 --metric latency_ms=10
parabok score --repo . --key try-2 --variant PREFIKS --metric tests_passed=1 --metric latency_ms=1
parabok score --repo . --key try-3 --variant PREFIKS --metric tests_passed=0 --metric latency_ms=20
```

Две первые несравнимы и остаются на границе. Третья хуже по обеим мерам, уходит с границы и остаётся в `why`. У каждого измерения свой ключ. Повтор вызова с тем же ключом и теми же числами ничего нового не записывает.

## Закрыть намеренно

```text
parabok reject --repo . --variant PREFIKS --reason "инвалидация кеша ломается при параллельной записи"
parabok spend --repo . --campaign poisk --tokens 15000 --note "сессия гипотезы" --agent researcher
```

## Держать мусор вне дерева

В посеянной папке, `.parabokignore`:

```text
# отчёт
lab/reports
```

Два клона с тем же файлом оставляют те же пути снаружи. Удаление файла возвращает `lab/reports` при следующем обходе. Уже записанные гипотезы не переписываются.

# Voorbeelden

Elk blok hieronder is één vraag met meer dan één poging. De getallen zijn metingen. Git krijgt alleen de poging die een persoon goedkeurt.

## Een campagne openen

```text
parabok init --repo .
parabok campaign create zoek --metric tests_passed:higher --metric latency_ms:lower
parabok seed --repo . --campaign zoek --path ./hypothese --premise "de cache past op schijf" --assumption "de schijf is lokaal" --intent "minder leesacties" --agent researcher
```

De JSON van seed bevat de variant, de boom, hoeveel bestanden binnenkwamen en welke zwaarder wogen.

## De volgende hypothese

```text
parabok record --repo . --workspace ./hypothese --parent OUDER_PREFIX --premise "de index is een boom" --assumption "de sleutels zijn gesorteerd" --intent "een kortere zoekactie" --agent researcher --edge mutate
parabok score --repo . --key first-run --variant VARIANT_PREFIX --metric tests_passed=16 --metric latency_ms=4
```

## Zien wat nog meedingt

```text
parabok context --repo . --campaign zoek --view summary
parabok frontier --repo . --campaign zoek
parabok why --repo . PREFIX
parabok recall --repo . --campaign zoek --query "boom"
parabok compare --repo . PREFIX_A PREFIX_B
```

Een `why` van een voorbijgestreefde hypothese, zonder `reject`, noemt wie won, de maat, en zegt dat het motief niet is vastgelegd.

## Meerdere metingen van dezelfde hypothese

```text
parabok score --repo . --key try-1 --variant PREFIX --metric tests_passed=10 --metric latency_ms=10
parabok score --repo . --key try-2 --variant PREFIX --metric tests_passed=1 --metric latency_ms=1
parabok score --repo . --key try-3 --variant PREFIX --metric tests_passed=0 --metric latency_ms=20
```

De eerste twee zijn onvergelijkbaar en blijven op de grens. De derde is slechter op beide maten, verlaat de grens en blijft in `why`. Elke meting heeft een eigen sleutel. Een aanroep herhalen met dezelfde sleutel en dezelfde getallen registreert niets nieuws.

## Bewust afsluiten

```text
parabok reject --repo . --variant PREFIX --reason "cache-invalidatie breekt bij gelijktijdig schrijven"
parabok spend --repo . --campaign zoek --tokens 15000 --note "sessie van de hypothese" --agent researcher
```

## Rommel uit de boom houden

In de gezaaide map, `.parabokignore`:

```text
# rapport
lab/reports
```

Twee klonen met hetzelfde bestand laten dezelfde paden weg. Het bestand wissen laat `lab/reports` terugkomen bij de volgende scan. Al vastgelegde hypothesen worden niet herschreven.

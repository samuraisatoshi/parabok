# Ejemplos

Cada bloque de abajo es una pregunta con más de un intento. Los números son mediciones. Git recibe solo el intento que una persona aprueba.

## Abrir una campaña

```text
parabok init --repo .
parabok campaign create busca --metric tests_passed:higher --metric latency_ms:lower
parabok seed --repo . --campaign busca --path ./hipotesis --premise "la caché cabe en disco" --assumption "el disco es local" --intent "menos lecturas" --agent researcher
```

El JSON del seed trae la variante, el árbol, cuántos archivos entraron y cuáles pesaron más.

## La hipótesis siguiente

```text
parabok record --repo . --workspace ./hipotesis --parent PREFIJO_PADRE --premise "el índice es un árbol" --assumption "las claves están ordenadas" --intent "búsqueda más corta" --agent researcher --edge mutate
parabok score --repo . --key first-run --variant PREFIJO_VARIANTE --metric tests_passed=16 --metric latency_ms=4
```

## Ver lo que todavía compite

```text
parabok context --repo . --campaign busca --view summary
parabok frontier --repo . --campaign busca
parabok why --repo . PREFIJO
parabok recall --repo . --campaign busca --query "árbol"
parabok compare --repo . PREFIJO_A PREFIJO_B
```

Un `why` de una hipótesis superada, sin `reject`, nombra quién ganó, la métrica y dice que el motivo no quedó registrado.

## Varias mediciones de la misma hipótesis

```text
parabok score --repo . --key try-1 --variant PREFIJO --metric tests_passed=10 --metric latency_ms=10
parabok score --repo . --key try-2 --variant PREFIJO --metric tests_passed=1 --metric latency_ms=1
parabok score --repo . --key try-3 --variant PREFIJO --metric tests_passed=0 --metric latency_ms=20
```

Las dos primeras son incomparables y se quedan en la frontera. La tercera es peor en las dos métricas, sale de la frontera y continúa en el `why`. Cada medición tiene su clave. Repetir una llamada con la misma clave y los mismos números no registra nada nuevo.

## Cerrar a propósito

```text
parabok reject --repo . --variant PREFIJO --reason "la invalidación de la caché se rompe con escritura concurrente"
parabok spend --repo . --campaign busca --tokens 15000 --note "sesión de la hipótesis" --agent researcher
```

## Sacar basura del árbol

En la carpeta sembrada, `.parabokignore`:

```text
# informe
lab/reports
```

Dos clones con el mismo archivo dejan fuera los mismos caminos. Borrar el archivo hace que `lab/reports` vuelva en el recorrido siguiente. Las hipótesis ya grabadas no se reescriben.

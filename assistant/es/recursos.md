# Recursos

Una persona que nunca vio Parabok necesita una frase antes de estos nombres. Parabok guarda los intentos que no deben volverse commits. Cada intento es la idea, los archivos y los números. Los intentos que nadie superó en todos los números todavía compiten. `promote --dest` materializa los archivos aprobados en una carpeta; `--git` también crea un commit en un worktree de Git existente. Los nombres de abajo son los que usan los comandos y el JSON.

## Qué es una hipótesis

El identificador es el hash BLAKE3 de los bytes canónicos: árbol, padres, arista, premisa, causas, revisión, intención y agente. El nombre de la campaña, la fecha, las mediciones y el gasto de tokens no entran en el hash. La misma hipótesis es el mismo nodo.

Aristas:

- `seed` — el único origen.
- `mutate` — los archivos cambiaron y la creencia sigue. Es la arista predeterminada de `record`.
- `revert` — el paso vuelve a una hipótesis anterior.
- `revise_premise` — cambió la propia creencia.
- `synthesize` — dos o más padres.

Estado, en los valores JSON:

- `on_frontier` — medida, y ninguna otra hipótesis la supera.
- `superseded` — medida, y otra de la frontera es mejor.
- `rejected` — alguien grabó el motivo.
- `unmeasured` — aún no hay ensayo completo para el esquema de la campaña.

Salir de la frontera no graba rechazo. Si no hay motivo, la lectura dice que el motivo no quedó registrado (para `superseded`, también nombra quién ganó y la métrica; para `unmeasured`, no hay ganador). En es esa frase es `El motivo no quedó registrado.`

El texto que ve la persona sigue el idioma del computador (`LC_ALL`, después `LC_MESSAGES`, después `LANG`). Los cuatro valores JSON de arriba no cambian. El agente lee el campo `status`, no la frase traducida.

## Dónde quedan los archivos

El store es `.parabok/` en el directorio de `--repo`: log solo de añadido, pack y SQLite. En la carpeta sembrada quedan `.parabok-workspace` y `.parabok-index`.

Mantenga `.parabok/` en un disco local. Un store en una carpeta de red, o en Dropbox, OneDrive, iCloud Drive o una carpeta sincronizada similar, hace que cada comando con `--format json` añada un elemento en `warnings` con `code` `shared_folder` (un resultado en lista conserva su forma y el aviso va a stderr; `--format text` imprime el aviso en stdout). Los procesos de una máquina toman un bloqueo de archivo sobre el log de objetos y esperan un tiempo acotado; luego fallan con `store_busy`.

El recorrido no lee `.gitignore`. Salta `.git`, `.parabok`, `target`, `node_modules`, `.build` y `DerivedData`. Un `.parabokignore` en la raíz de la carpeta sembrada lista prefijos relativos; ese archivo, `.parabok-workspace` y `.parabok-index` no entran en el hash. Un symlink en el recorrido es un error. Evite hardlinks entre árboles (el recorrido no los detecta).

## Comandos

`--repo` apunta el store. `--format` es `json` (predeterminado) o `text`.

Lectura, antes de actuar:

- `context` — mapa de la campaña: problema, causas, agentes, interacciones, tokens, edad y ramificaciones. `--view summary` es la primera lectura: frontera, callejones sin salida, lo que falta medir, ids cortos. `--view tree` es una tabla con todas las hipótesis. `--view full` es el mapa entero y es grande (en la CLI el valor predeterminado es `full`; en el MCP `context` es `summary`). Una tabla da `cols` una vez y un array por fila; `n` es su largo real y `omitted` las filas cortadas (`--limit`, `--depth` en tree, `--ids full` para ids de 64 hex).
- `guide` — comandos más el mapa del repositorio abierto.
- `frontier` — lo que todavía compite.
- `why` — una hipótesis: causa, medición, quién la superó, padres e hijos. Acepta varios ids y lista las promociones de cada uno.
- `recall` — búsqueda por la premisa vía SQLite FTS5 (`unicode61`). Devuelve estado y padre. Los acentos latinos se normalizan; el tonos griego se compara literalmente.
- `compare` — dos hipótesis medidas: quién se queda y qué archivos cambiaron.
- `file-diff` — el texto de un camino entre dos hipótesis.
- `status` — la carpeta de trabajo contra la hipótesis materializada.
- `backtrack` — vuelve a un padre.

Escritura:

- `init` — crea el store.
- `campaign create NOMBRE --metric nombre:higher|lower` — el esquema. Puede haber más de una métrica.
- `seed` — la primera hipótesis de la campaña. El segundo origen se rechaza. El camino siguiente es `record`.
- `record` — la carpeta cambió. Sin `--parent`, el padre es la hipótesis del workspace, y el workspace pasa a apuntar a la hipótesis nueva. Arista predeterminada: `mutate` (`synthesize` exige dos o más `--parent`; `revise_premise` acepta `--revises`, usando el primer padre por defecto). Cada escritura (`record`, `score`, `reject`) responde con `status` y con `next`: un array JSON con el siguiente paso (vacío si no aplica), por ejemplo `[{"do":"score","variant":ID,"metrics":[...]}]` o `[{"do":"record","parent":ID}]`. `score` también dice `entered` (la frontera ahora contiene esta hipótesis) y `beat` (los ids que sacó de la frontera). Siga `next` en vez de releer la campaña; un `score` repetido no informa cambios.
- `score --key CLAVE --metric nombre=número` — añade un ensayo en la misma variante. El identificador no cambia. No borra los anteriores. `--key` es obligatoria sin `--from-trace` (de 1 a 128 caracteres de `A-Za-z0-9._:-`). La misma clave con los mismos números responde `duplicate: true` y no escribe nada. La misma clave con otros números falla con `idempotency_conflict`. `score --from-trace ARCHIVO` (o `-` para stdin) lee un archivo `tlcrs.trace.v1` escrito por `tlc-rs --tlcrs-trace-json=ARCHIVO` y deriva `violations` (0 o 1), `proof` (0 o 1), `dead_actions` y `states`; conserva las que la campaña declara y se puede combinar con `--metric` para el resto. Sin `--key`, la clave es `tlc:` más un hash del veredicto, así que leer el mismo resultado dos veces da `duplicate`. Una ejecución que no decidió la afirmación (`CONFIG_ERROR`, `SYNTAX_OR_SEMA_ERROR`) se rechaza con `context.field`. Parabok nunca ejecuta tlc-rs.
- `reject --reason "..."` — acto explícito. El motivo queda en el grafo.
- `spend --tokens N` — libro aparte. No entra en el hash, no es métrica y no traba `record`. Cero tokens se rechaza.
- `materialize` — copia la hipótesis a una carpeta.
- `promote` — `--dest` materializa la variante ganadora en una carpeta; `--git` requiere un worktree de Git y crea un commit. Ningún modo hace merge ni elimina del destino rutas ausentes de la variante. Solo se promueve una variante en la frontera; cualquier otra recibe `not_on_frontier`, con su estado y los ids de la frontera. `--force --reason <texto>` es una excepción humana que la política en `PARABOK_FORCE_PROMOTE` (`deny` por defecto, `tty`, `allow`) puede rechazar con `force_denied`; el `promote` del MCP no tiene force. Repetir un promote al mismo destino devuelve `already_promoted`.
- `pack` — compacta blobs fríos. No cambia la lectura de status ni de record.

Visores, todos llaman al ejecutable:

- `web` — página en `127.0.0.1:9420`.
- `tui` — terminal.
- `mcp` — servidor MCP en stdio o Streamable HTTP (`--http <bind>`, con `POST/GET/DELETE /mcp`, `/healthz`, `--bearer-env` y `--allow-remote` opcionales); ejecuta herramientas in-process y soporta multi-workspace mediante `roots/list`, `?repo=<urlencoded>` y `PARABOK_REPO`. También expone `capabilities`, `doctor` y `export` (JSON/TSV, etiquetas `--ref clave=valor`), `parabok://contract` y `parabok://contract/{part}`.
- `setup <runner>` — configura `claude-code`, `opencode`, `antigravity`, `cursor`, `grok`, `codex` o `all` con `--transport stdio|http` y `--url` (`--dry-run` no escribe nada; es solo CLI).
- `obsidian` — instala el visor en el vault. El comando en Obsidian es Open Parabok.

Remoto: `serve`, `push`, `fetch`. El remoto no hace checkout ni merge. No reenvía un objeto que el otro lado ya tiene.

## Frontera

Entran todas las mediciones completas que nadie supera. Dos mediciones incomparables de la misma hipótesis se quedan las dos. Una medición estrictamente peor sale de la frontera y permanece en el historial. No se mezcla la métrica de un ensayo con la de otro. La hipótesis rechazada queda fuera. Dos hipótesis incomparables siguen las dos. No se funde la campaña para forzar un ganador.

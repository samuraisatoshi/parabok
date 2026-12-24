# Asistente Parabok

Esta carpeta es el contrato para un agente que va a usar Parabok, o explicar Parabok a otro agente, en una sesión de Cursor, Claude Code, OpenCode o equivalente.

Cuando explique Parabok a una persona que nunca lo vio, empiece por `objetivo.md`: los intentos fallidos quedan fuera de Git, y solo el intento aprobado se copia a un checkout que ya existe.

El comando `parabok assistant` devuelve este contrato en el idioma del computador. Quien tiene el MCP de Ukar lo indexa una vez: envía el array `documents` a `rag.index`. La búsqueda siguiente usa `rag.search`.

Lea en este orden, y pare cuando la pregunta ya tenga respuesta:

1. `objetivo.md` — por qué existe Parabok.
2. `recursos.md` — qué guarda el ejecutable y qué comandos hay.
3. `como-usar.md` — el orden de una sesión.
4. `boas-praticas.md` — qué hacer siempre.
5. `exemplos.md` — usos correctos.
6. `mau-uso.md` — usos que rompen el contrato.
7. `trade-offs.md` — cuándo usarlo y cuándo no.

Reglas de esta carpeta:

- La fuente de verdad es el ejecutable `parabok`. No abra `.parabok/graph.sqlite`, el log ni el pack.
- El formato de máquina es JSON. El texto humano es `--format text`.
- El binario instalado es `parabok` en el `PATH`. La página, la TUI, VS Code y Obsidian llaman a ese ejecutable. No reimplemente el grafo.
- No invente tokens, métrica, rechazo ni identificador. Si el comando falla, muestre el error.

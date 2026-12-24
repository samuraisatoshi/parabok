# Buenas prácticas

Escriba la creencia con palabras de una persona. Guarde cada intento. Un número peor no borra el intento, y no escribe el motivo por usted.

- La premisa es el problema en lenguaje de persona. El hash no es el nombre de la hipótesis.
- Cada causa queda en la hipótesis que la asume. Varias causas no se vuelven una sola frase de la campaña.
- `context` es la primera lectura de la sesión. `frontier` responde qué todavía compite. `why` responde una hipótesis.
- Grabe un ensayo completo para todas las métricas del esquema. La frontera ignora el ensayo incompleto.
- Deje el ensayo peor en el historial. Documenta el intento.
- Rechace solo con un motivo escrito por quien decidió. La dominancia no es muerte.
- Use `.parabokignore` en la carpeta sembrada para lo que no es la hipótesis. No cuente con el `.gitignore` de Git.
- El store sigue a `--repo`. Los marcadores quedan en la carpeta sembrada.
- Muestre la premisa, el estado y la métrica. Muestre el hash solo cuando el agente necesita pasar el identificador a otro comando.
- `recall` con una palabra de la premisa (FTS5 `unicode61` normaliza acentos latinos; mantenga diacríticos no latinos como están escritos). Una búsqueda vacía o solo con puntuación es un error.
- `spend` registra lo que la sesión de hecho consumió. No es presupuesto, no es métrica y no bloquea `record`.
- La página, la TUI, VS Code y Obsidian ya hablan en premisa. No reabra el SQLite para “mejorar” el visor.

# Cómo usar

Los pasos de abajo usan los nombres de los comandos. Un intento es una hipótesis. Una medición es un ensayo. Los intentos que nadie superó en todos los números son la frontera.

1. `parabok context --campaign NOMBRE --view summary` antes de proponer, medir o descartar.
2. Si la campaña no existe: `parabok init --repo .` y `parabok campaign create NOMBRE --metric metrica:higher`.
3. La primera hipótesis es `seed` de la carpeta que contiene los archivos de la hipótesis, con `--premise`, `--assumption`, `--intent` y `--agent`.
4. Cambió un archivo: `record`. Sin `--parent`, el padre es la hipótesis a la que apunta el workspace. `record` pasa a apuntar el workspace a la hipótesis nueva, así que el `record` siguiente se encadena a ella. Dos hijos del seed piden `--parent` con el id del seed, o `materialize` del seed en una carpeta nueva o vacía antes de cada `record`. No haga otro `seed`.
5. Hay un número real de la métrica declarada: `score`. Un ensayo incompleto no entra en la frontera.
6. `frontier` muestra lo que todavía compite. `why` explica una hipótesis. `recall --query` la encuentra por el texto de la premisa.
7. Dos medidas concretas: `compare`.
8. La hipótesis murió por un motivo conocido: `reject --reason`. Sin motivo, no rechace. La lectura ya dice que el motivo no quedó registrado.
9. La sesión gastó tokens y ese número se conoce: `spend`. No estime.
10. Use `promote --dest` para materializar la variante elegida en una carpeta, o `promote --git` para crear un commit en un worktree de Git existente.

Prefijo de identificador: de 8 a 64 caracteres hexadecimales, sin ambigüedad (`fetch --variant` exige el hash hex completo de 64 caracteres).

Para otro agente en la misma máquina, el canal es el ejecutable o `parabok mcp`. La página y la TUI son para la persona. No las sustituya por una lectura directa de la base.

# Parabok operational assistant

Run `parabok assistant`. It embeds and returns the 8 localized documents (`indice`, `objetivo`, `recursos`, `como-usar`, `boas-praticas`, `exemplos`, `mau-uso`, `trade-offs`) in the computer's language, supports `--part <name>`, and is also served as MCP resources `parabok://contract` and `parabok://contract/{part}`. It does not depend on this root file being open.

The contract opens in plain language: failed attempts stay out of Git, and only the approved attempt is copied into a checkout that already exists.

Detection, when choosing a folder by hand: `LC_ALL`, then `LC_MESSAGES`, then `LANG`. Skip an empty value, `C`, and `POSIX`. Map `pt` to `pt-BR/`, `en` to `en-US/`, and `es`, `fr`, `nl`, `el`, `pl`, `ru` to the folder of that name. Anything else uses `en-US/`.

An agent that also uses an optional external Ukar MCP can index the contract once by submitting the `documents` array from `parabok assistant` to `rag.index`, then searching with `rag.search`.

The executable is the source of truth. Do not open `.parabok/graph.sqlite`, the log, or the pack.

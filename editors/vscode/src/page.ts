export function pageHtml(): string {
  return `<!DOCTYPE html>
<html lang="pt">
<head>
<meta charset="utf-8" />
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline';" />
<style>
  body { font: 13px/1.45 ui-sans-serif, sans-serif; margin: 0; color: var(--vscode-foreground); background: var(--vscode-editor-background); }
  header, main { padding: 12px; }
  header { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; border-bottom: 1px solid var(--vscode-panel-border); }
  .brand { display: inline-flex; align-items: center; gap: 6px; font-weight: 600; margin-right: 4px; }
  select, button, input { font: inherit; color: inherit; background: var(--vscode-input-background); border: 1px solid var(--vscode-input-border, transparent); padding: 4px 8px; }
  ul { list-style: none; padding: 0; margin: 8px 0; }
  li { display: flex; gap: 8px; align-items: center; padding: 4px 0; }
  .claim { flex: 1; }
  pre { white-space: pre-wrap; }
  .error { color: var(--vscode-errorForeground); }
</style>
</head>
<body>
<header>
  <span class="brand"><svg width="24" height="24" viewBox="0 0 128 128" fill="none" role="img" aria-label="Parabok"><defs><linearGradient id="pb-hex" x1="16" y1="12" x2="112" y2="116" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#0EA5E9"/><stop offset="50%" stop-color="#10B981"/><stop offset="100%" stop-color="#F5B041"/></linearGradient></defs><polygon points="64,6 114,35 114,93 64,122 14,93 14,35" fill="#0A1424" stroke="url(#pb-hex)" stroke-width="6" stroke-linejoin="round"/><path d="M64 22 C84 26 94 34 98 42 C99 60 98 72 98 86" stroke="#0EA5E9" stroke-width="4" stroke-linecap="round"/><path d="M46 90 V42 H67 C77 42 84 48.5 84 57.5 C84 66.5 77 73 67 73 H46" stroke="#F8FAFC" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/><circle cx="30" cy="86" r="5" fill="#1B3B6F" stroke="#0EA5E9" stroke-width="2"/><circle cx="64" cy="22" r="5.5" fill="#10B981"/><circle cx="98" cy="42" r="5.5" fill="#0EA5E9"/><circle cx="98" cy="86" r="5.5" fill="#F5B041"/></svg>Parabok</span>
  <label>Campanha <select id="campaign"></select></label>
  <form id="recall"><input id="query" placeholder="o que a hipótese afirma" /><button>Buscar</button></form>
</header>
<main>
  <p id="marks"></p>
  <p id="error" class="error"></p>
  <div id="actions"></div>
  <ul id="frontier"></ul>
  <ul id="paths"></ul>
  <pre id="body"></pre>
</main>
<script>
const vscode = acquireVsCodeApi();
const byId = (id) => document.getElementById(id);
function button(label, message) {
  const node = document.createElement("button");
  node.type = "button";
  node.textContent = label;
  node.addEventListener("click", () => vscode.postMessage(message));
  return node;
}
function render(state) {
  const campaign = byId("campaign");
  campaign.replaceChildren();
  for (const name of state.campaigns) {
    const option = document.createElement("option");
    option.value = name;
    option.textContent = name;
    option.selected = name === state.campaign;
    campaign.append(option);
  }
  byId("marks").textContent = "Uma: " + (state.one || "nenhuma") + "    Outra: " + (state.other || "nenhuma");
  byId("error").textContent = state.error || "";
  byId("body").textContent = state.body || "";
  const actions = byId("actions");
  actions.replaceChildren();
  if (state.one && state.other) actions.append(button("Qual fica", { type: "compare" }));
  const frontier = byId("frontier");
  frontier.replaceChildren();
  for (const row of state.frontier) {
    const item = document.createElement("li");
    const claim = document.createElement("span");
    claim.className = "claim";
    claim.textContent = row.label;
    item.append(
      claim,
      button("Premissa", { type: "why", variant: row.variant }),
      button("Uma", { type: "mark", side: "one", variant: row.variant }),
      button("Outra", { type: "mark", side: "other", variant: row.variant })
    );
    frontier.append(item);
  }
  const paths = byId("paths");
  paths.replaceChildren();
  for (const entry of state.paths) {
    const item = document.createElement("li");
    item.append(button(entry.label, { type: "file", path: entry.path }));
    paths.append(item);
  }
}
byId("campaign").addEventListener("change", (event) => {
  vscode.postMessage({ type: "campaign", name: event.target.value });
});
byId("recall").addEventListener("submit", (event) => {
  event.preventDefault();
  vscode.postMessage({ type: "recall", query: byId("query").value });
});
window.addEventListener("message", (event) => render(event.data));
</script>
</body>
</html>`;
}

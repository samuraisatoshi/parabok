// Tools that only read the repository. Every description says when to call and when not to.
use super::model::{READ, Tool, choice, prefix, prefixes, text, texts, whole};

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "context",
        about: "Read the campaign before you act: what is on the frontier, what was rejected and why, what still lacks a measurement, and the next call. The default view `summary` is small and is the right first read. Use `tree` to see every hypothesis with its parent. Use `full` only when you need the whole map, which is large.",
        command: &["context"],
        fields: &[
            text(
                "campaign",
                "--campaign",
                "Campaign name. Omit it when the repository has one campaign.",
            ),
            choice(
                "view",
                "--view",
                &["summary", "tree", "full"],
                Some("summary"),
                "summary: frontier, dead ends with reasons, unmeasured, next call. tree: one table of every hypothesis. full: the whole map, large.",
            ),
            whole(
                "limit",
                "--limit",
                "Rows per table in summary and tree. Default 10 and 50. Counts `n` and `omitted` tell what was cut.",
            ),
            whole(
                "depth",
                "--depth",
                "tree only: generations to show from the origin; 0 is the origin alone.",
            ),
            choice(
                "ids",
                "--ids",
                &["short", "full"],
                None,
                "summary and tree only: short ids of 12 or more hex characters that resolve to one hypothesis (default), or full 64-hex ids.",
            ),
        ],
        notes: READ,
    },
    Tool {
        name: "frontier",
        about: "List the hypotheses that no measured hypothesis beats, with their numbers. Call it to pick what to build on. For why a hypothesis is not here, call `why`; for the whole campaign, call `context`.",
        command: &["frontier"],
        fields: &[text(
            "campaign",
            "--campaign",
            "Campaign name. Omit it when the repository has one campaign.",
        )],
        notes: READ,
    },
    Tool {
        name: "why",
        about: "Explain one or more hypotheses: premise, assumptions, parents, children, every trial, whether it is on the frontier, who beat it, and the rejection reason. Call it before you repeat or extend an idea. With several variants the result is `{items: [...]}`, one object each.",
        command: &["why"],
        fields: &[
            prefix(
                "variant",
                "",
                "The hypothesis to explain. Default: the one the workspace points at.",
            ),
            prefixes(
                "variants",
                "",
                "Several hypotheses, to explain in one call.",
            ),
        ],
        notes: READ,
    },
    Tool {
        name: "recall",
        about: "Find hypotheses by words of their premise and see their status and parents. Call it before you propose something, to learn whether it was tried. It matches text, not meaning.",
        command: &["recall"],
        fields: &[
            text(
                "campaign",
                "--campaign",
                "Campaign name. Omit it when the repository has one campaign.",
            ),
            text("query", "--query", "Words to look for in premises.").must(),
        ],
        notes: READ,
    },
    Tool {
        name: "compare",
        about: "Compare two hypotheses of one campaign: files added, removed and changed, the numbers side by side, and who dominates. Call it to decide between two candidates.",
        command: &["compare"],
        fields: &[
            prefix("left", "", "First hypothesis.").must(),
            prefix("right", "", "Second hypothesis.").must(),
        ],
        notes: READ,
    },
    Tool {
        name: "file_diff",
        about: "Show the diff of one file between two hypotheses. Call it after `compare` when you need the lines. Do not call it to read a file: materialize the hypothesis.",
        command: &["file-diff"],
        fields: &[
            prefix("left", "", "First hypothesis.").must(),
            prefix("right", "", "Second hypothesis.").must(),
            text(
                "path",
                "--path",
                "Path of the file inside the hypothesis, for example `src/lib.rs`.",
            )
            .must(),
        ],
        notes: READ,
    },
    Tool {
        name: "campaign_list",
        about: "List the campaigns of the repository and the metrics each one declares. Call it when you do not know the campaign name.",
        command: &["campaign", "list"],
        fields: &[],
        notes: READ,
    },
    Tool {
        name: "status",
        about: "Show which hypothesis a workspace folder points at, whether its files changed since, and where it stands on the frontier. Call it before `record` to see what will be stored.",
        command: &["status"],
        fields: &[text(
            "workspace",
            "--workspace",
            "Workspace folder. Default: the server's working folder.",
        )],
        notes: READ,
    },
    Tool {
        name: "guide",
        about: "Return the commands, when to call each, and a summary of every campaign in the open repository. Call it once at the start when you know nothing about this repository.",
        command: &["guide"],
        fields: &[],
        notes: READ,
    },
    Tool {
        name: "capabilities",
        about: "Return machine-readable metadata about this Parabok binary: version, store schema version, MCP transports, tools, resources, prompts, harnesses, and supported features.",
        command: &["capabilities"],
        fields: &[],
        notes: READ,
    },
    Tool {
        name: "doctor",
        about: "Run read-only health and integrity checks on a Parabok repository (SQLite integrity, WAL mode, object log header and tail, lock availability, and shared folder risk).",
        command: &["doctor"],
        fields: &[],
        notes: READ,
    },
    Tool {
        name: "export",
        about: "Export frontier hypotheses, rejections, promotions, and token spends with their external correlation tags (`refs`) for governance, audit, or ledger sync.",
        command: &["export"],
        fields: &[
            text("campaign", "--campaign", "Campaign name. Omit it to export every campaign in the repository."),
            choice(
                "include",
                "--include",
                &["all", "frontier", "rejections", "promotions", "spends"],
                Some("all"),
                "Which sections to include in the exported payload.",
            ),
            text("since", "--since", "Only include items created at or after this Unix ms or UTC ISO-8601 timestamp."),
            texts("refs", "--ref", "Only include items carrying every given `key=value` correlation tag."),
        ],
        notes: READ,
    },
    Tool {
        name: "assistant",
        about: "Return the operating contract of Parabok in the language of this computer, as documents ready to index. Call it once per session when you will operate Parabok for a long time. An agent with the Ukar MCP submits the `documents` array to `rag.index`.",
        command: &["assistant"],
        fields: &[choice(
            "part",
            "--part",
            &[
                "indice",
                "objetivo",
                "recursos",
                "como-usar",
                "boas-praticas",
                "exemplos",
                "mau-uso",
                "trade-offs",
            ],
            None,
            "One document of the contract. Omit it for all eight.",
        )],
        notes: READ,
    },
];

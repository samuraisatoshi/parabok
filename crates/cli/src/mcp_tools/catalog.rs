// Tools that change the repository. Every description says when to call and when not to.
use super::model::{
    ADD, ADD_ONCE, DESTRUCTIVE, REMOTE, Tool, choice, prefix, prefixes, text, texts,
};

const EDGES: &[&str] = &["mutate", "revert", "revise_premise", "synthesize"];

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "init",
        about: "Create an empty Parabok repository. Call it once per project, before any campaign. Do not call it to open a repository that exists; every other tool already does that.",
        command: &["init"],
        fields: &[],
        notes: ADD,
    },
    Tool {
        name: "campaign_create",
        about: "Declare a campaign: a name and the metrics every hypothesis will be measured on, each with a direction. Call it once, before the first seed. The metrics cannot change later, so list every number that decides whether a hypothesis wins.",
        command: &["campaign", "create"],
        fields: &[
            text("name", "", "Campaign name, for example `search-latency`.").must(),
            texts(
                "metrics",
                "--metric",
                "One entry per metric, written `name:higher` or `name:lower`: the direction in which the number improves.",
            )
            .must(),
        ],
        notes: ADD,
    },
    Tool {
        name: "seed",
        about: "Store the first hypothesis of a campaign from a folder: the problem you start from, as a claim. Call it once per campaign. For every later hypothesis call `record`.",
        command: &["seed"],
        fields: &[
            text("campaign", "--campaign", "Campaign name. Omit it when the repository has one campaign."),
            text("path", "--path", "Folder to store. It becomes the workspace of this hypothesis.").must(),
            text("premise", "--premise", "What you believe is true, as one sentence another agent can contradict.").must(),
            texts("assumptions", "--assumption", "What the premise depends on, one entry each."),
            text("intent", "--intent", "What you plan to do next, in a sentence."),
            text("agent", "--agent", "Who is writing: the agent or model name. Default `agent`."),
            texts("refs", "--ref", "External correlation tags written `key=value` (for example `card=CD-123`)."),
        ],
        notes: ADD,
    },
    Tool {
        name: "materialize",
        about: "Write the files of one hypothesis into an empty folder and make that folder its workspace. Call it to work on an older hypothesis in parallel. The folder must not exist or must be empty.",
        command: &["materialize"],
        fields: &[
            prefix("variant", "--variant", "The hypothesis to write out.").must(),
            text("into", "--into", "Empty or new folder that receives the files.").must(),
        ],
        notes: ADD,
    },
    Tool {
        name: "record",
        about: "Store what the workspace folder holds now as a new hypothesis, with the premise that explains the change. Call it after you edit the folder and before you measure. It does not measure: call `score` next. For a first hypothesis use `seed`.",
        command: &["record"],
        fields: &[
            text("workspace", "--workspace", "Workspace folder. Default: the server's working folder."),
            choice(
                "edge",
                "--edge",
                EDGES,
                Some("mutate"),
                "How this hypothesis relates to its parent: mutate (a change), revert (go back), revise_premise (the belief changed, not the files) or synthesize (merge several parents).",
            ),
            text("premise", "--premise", "What you believe is true after this change, as one sentence.").must(),
            texts("assumptions", "--assumption", "What the premise depends on, one entry each."),
            prefix("revises", "--revises", "Id prefix of the hypothesis whose premise this one revises. Only with edge revise_premise."),
            text("intent", "--intent", "What you plan to do next, in a sentence."),
            text("agent", "--agent", "Who is writing: the agent or model name. Default `agent`."),
            prefixes("parents", "--parent", "Id prefixes of the parents. Default: the hypothesis the workspace points at."),
            texts("refs", "--ref", "External correlation tags written `key=value` (for example `card=CD-123`)."),
        ],
        notes: ADD,
    },
    Tool {
        name: "score",
        about: "Write the measurements of one hypothesis and learn at once whether it entered the Pareto frontier, what it beat, and the next call. Give every metric of the campaign, with `key`, or give `from_trace`. The same `key` with the same numbers is safe to repeat; a different key writes a new trial. Do not use it to discard a hypothesis: call `reject`.",
        command: &["score"],
        fields: &[
            prefix("variant", "--variant", "Hypothesis to measure. Default: the one the workspace points at."),
            text("key", "--key", "Your name for this attempt, 1 to 128 characters from A-Za-z0-9._:- . Send the same key when you retry. Not needed with from_trace.")
                .unless("from_trace"),
            text("from_trace", "--from-trace", "Path of a tlcrs.trace.v1 file written by tlc-rs. Its verdict becomes the metrics violations, proof, dead_actions and states that the campaign declares."),
            texts("metrics", "--metric", "One entry per number, written `name=value`, for example `latency_ms=41.5`.")
                .unless("from_trace"),
        ],
        notes: ADD_ONCE,
    },
    Tool {
        name: "reject",
        about: "Mark a hypothesis as a dead end, with the reason. Rejected hypotheses leave the frontier and the next agent sees the reason, so it does not repeat the attempt. Call it when measurement is not needed to know the idea is wrong. A hypothesis that merely lost to another one needs no call: it is superseded already.",
        command: &["reject"],
        fields: &[
            prefix("variant", "--variant", "Hypothesis to reject. Default: the one the workspace points at."),
            text("reason", "--reason", "Why it is a dead end, in a sentence another agent can act on.").must(),
            texts("refs", "--ref", "External correlation tags written `key=value` (for example `session=ses-1`)."),
        ],
        notes: DESTRUCTIVE,
    },
    Tool {
        name: "backtrack",
        about: "Go back to the parent of a hypothesis, optionally writing the parent's files into a folder. Call it when a line of work failed and you want to resume from before it. Use `reject` to record that the line failed.",
        command: &["backtrack"],
        fields: &[
            prefix("variant", "", "The hypothesis to leave.").must(),
            text("into", "--into", "Empty or new folder that receives the parent's files."),
        ],
        notes: ADD,
    },
    Tool {
        name: "pack",
        about: "Compact cold objects of the store to save disk. Call it rarely, when the store grew large. It does not change any hypothesis.",
        command: &["pack"],
        fields: &[],
        notes: ADD_ONCE,
    },
    Tool {
        name: "push",
        about: "Send one hypothesis and its history to another Parabok repository that you name. Call it to share work between machines. Do not call it to back up: the repository is local files.",
        command: &["push"],
        fields: &[
            text("to", "--to", "The `host:port` where a person runs `parabok serve` for the other repository, for example `127.0.0.1:9419`.").must(),
            prefix("variant", "--variant", "The hypothesis to send.").must(),
            text("campaign", "--campaign", "Campaign name. Omit it when the repository has one campaign."),
        ],
        notes: REMOTE,
    },
    Tool {
        name: "fetch",
        about: "Receive one hypothesis and its history from another Parabok repository that you name. Call it to continue work started elsewhere.",
        command: &["fetch"],
        fields: &[
            text("from", "--from", "The `host:port` where a person runs `parabok serve` for the other repository, for example `127.0.0.1:9419`.").must(),
            super::model::hash("variant", "--variant", "Full 64-hex hypothesis id to receive.").must(),
            text("campaign", "--campaign", "Campaign name. Omit it when the repository has one campaign."),
        ],
        notes: REMOTE,
    },
    Tool {
        name: "promote",
        about: "Export a hypothesis that is on the frontier into a folder or a git work tree as a commit. Call it when the winner is ready to leave the research. It refuses hypotheses that are not on the frontier. Give `dest` or `git`.",
        command: &["promote"],
        fields: &[
            prefix("variant", "--variant", "The hypothesis to export.").must(),
            text("dest", "--dest", "Folder that receives the files."),
            text("git", "--git", "Git work tree that receives the files as a commit."),
            texts("refs", "--ref", "External correlation tags written `key=value` (for example `card=CD-123`)."),
        ],
        notes: DESTRUCTIVE,
    },
    Tool {
        name: "spend",
        about: "Record tokens an agent used on a campaign. Call it after a unit of work so the cost of the research is visible in `context`. It does not change any hypothesis.",
        command: &["spend"],
        fields: &[
            text("campaign", "--campaign", "Campaign name. Omit it when the repository has one campaign."),
            super::model::whole("tokens", "--tokens", "Tokens used, a whole number.").must(),
            text("note", "--note", "What the tokens were spent on."),
            text("agent", "--agent", "Who spent them. Default `agent`."),
            texts("refs", "--ref", "External correlation tags written `key=value` (for example `card=CD-123`)."),
        ],
        notes: ADD,
    },
];

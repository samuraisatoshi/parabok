use std::path::PathBuf;

use parabok_domain::{INVALID_USAGE, Result, coded};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Format {
    Json,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ViewKind {
    Full,
    Summary,
    Tree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Runner {
    ClaudeCode,
    Opencode,
    Antigravity,
    Cursor,
    Grok,
    Codex,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Transport {
    Stdio,
    Http,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Ids {
    Short,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ExportInclude {
    All,
    Frontier,
    Rejections,
    Promotions,
    Spends,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ExportLayout {
    Json,
    Tsv,
}

/// Parabok records hypotheses, their measurements and their frontier. Run `parabok assistant` first.
#[derive(Parser, Debug)]
#[command(name = "parabok", bin_name = "parabok", version)]
pub struct Cli {
    /// Parabok repository. Default: the one found from the current folder.
    #[arg(long, global = true)]
    pub repo: Option<PathBuf>,
    /// Output format: `json` for agents, `text` for people.
    #[arg(long, global = true, value_enum, default_value_t = Format::Json)]
    pub format: Format,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Create the Parabok repository in the current folder, or in `--repo`.
    Init,
    /// Declare or list campaigns: the named sets of metrics a hypothesis is measured on.
    Campaign {
        #[command(subcommand)]
        action: CampaignCommand,
    },
    /// Store the first hypothesis of a campaign from a folder: the problem you start from.
    Seed {
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
        /// Folder to store; it becomes the workspace of this hypothesis.
        #[arg(long)]
        path: PathBuf,
        /// What you believe is true, as one sentence another agent can contradict.
        #[arg(long)]
        premise: String,
        /// What the premise depends on; repeat the flag for each.
        #[arg(long = "assumption")]
        assumptions: Vec<String>,
        /// What you plan to do next.
        #[arg(long, default_value = "")]
        intent: String,
        /// Who is writing: the agent or model name.
        #[arg(long, default_value = "agent")]
        agent: String,
        /// External correlation tag written `key=value`; repeat for multiple tags.
        #[arg(long = "ref")]
        refs: Vec<String>,
    },
    /// Write the files of one hypothesis into an empty folder and make it its workspace.
    Materialize {
        /// Hypothesis id prefix, 8 to 64 hex characters.
        #[arg(long)]
        variant: String,
        /// Empty or new folder that receives the files.
        #[arg(long)]
        into: PathBuf,
    },
    /// Show which hypothesis a workspace points at, whether its files changed, and its place on the frontier.
    Status {
        /// Workspace folder. Default: the current folder.
        #[arg(long)]
        workspace: Option<PathBuf>,
    },
    /// Store the workspace folder as a new hypothesis, with the premise that explains the change. It does not measure.
    Record {
        /// Workspace folder. Default: the current folder.
        #[arg(long)]
        workspace: Option<PathBuf>,
        /// How this hypothesis relates to its parents: `mutate`, `revert`, `revise_premise` or `synthesize`.
        #[arg(long, default_value = "mutate")]
        edge: String,
        /// The sentence that explains the change.
        #[arg(long)]
        premise: String,
        /// What the premise depends on; repeat the flag for each.
        #[arg(long = "assumption")]
        assumptions: Vec<String>,
        /// Id prefix of the hypothesis whose premise this one revises; only with `revise_premise`.
        #[arg(long)]
        revises: Option<String>,
        /// What you plan to do next.
        #[arg(long, default_value = "")]
        intent: String,
        /// Who is writing: the agent or model name.
        #[arg(long, default_value = "agent")]
        agent: String,
        /// Id prefix of a parent; repeat for several. Default: the workspace hypothesis.
        #[arg(long = "parent")]
        parents: Vec<String>,
        /// External correlation tag written `key=value`; repeat for multiple tags.
        #[arg(long = "ref")]
        refs: Vec<String>,
    },
    /// Attach measurements to a hypothesis, by metric or from a tlc-rs trace. The same key replays without a second trial.
    Score {
        /// Hypothesis id prefix. Default: the hypothesis the workspace points at.
        #[arg(long)]
        variant: Option<String>,
        /// Idempotency key, 1 to 128 characters of `A-Za-z0-9._:-`. A replay stores nothing.
        #[arg(long, required_unless_present = "from_trace")]
        key: Option<String>,
        /// One measurement, written `name=value`; repeat the flag for each metric.
        #[arg(long = "metric", required_unless_present = "from_trace")]
        metrics: Vec<String>,
        /// A tlcrs.trace.v1 file, or `-` for stdin; its verdict becomes metrics.
        #[arg(long = "from-trace")]
        from_trace: Option<String>,
    },
    /// Mark a hypothesis as a dead end, with the reason. It leaves the frontier and the reason stays visible.
    Reject {
        /// Hypothesis id prefix. Default: the hypothesis the workspace points at.
        #[arg(long)]
        variant: Option<String>,
        /// Why this is a dead end, in a sentence another agent can read.
        #[arg(long)]
        reason: String,
        /// External correlation tag written `key=value`; repeat for multiple tags.
        #[arg(long = "ref")]
        refs: Vec<String>,
    },
    /// Compare two hypotheses of one campaign: files added, removed and changed, and the numbers side by side.
    Compare {
        /// First hypothesis id prefix.
        left: String,
        /// Second hypothesis id prefix.
        right: String,
    },
    /// Show the line diff of one file between two hypotheses.
    FileDiff {
        /// First hypothesis id prefix.
        left: String,
        /// Second hypothesis id prefix.
        right: String,
        /// File path inside the hypotheses.
        #[arg(long)]
        path: String,
    },
    /// List the hypotheses that no measured hypothesis beats, with their numbers.
    Frontier {
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
    },
    /// Find hypotheses by words of their premise; it matches text, not meaning.
    Recall {
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
        /// Words to look for in the premises.
        #[arg(long)]
        query: String,
    },
    /// Explain hypotheses: premise, parents, children, trials, frontier status and rejection reason.
    Why {
        /// Hypothesis id prefixes. Default: the hypothesis the workspace points at.
        variants: Vec<String>,
    },
    /// Go back to the parent of a hypothesis, optionally writing the parent's files into a folder.
    Backtrack {
        /// Hypothesis id prefix to leave.
        variant: String,
        /// Empty or new folder that receives the parent's files.
        #[arg(long)]
        into: Option<PathBuf>,
    },
    /// Compact cold objects of the store to save disk. It changes no hypothesis.
    Pack,
    /// Serve this repository to `push` and `fetch` over TCP. A person runs it; it never starts under MCP.
    Serve {
        /// Address and port to listen on.
        #[arg(long, default_value = "127.0.0.1:9419")]
        bind: String,
    },
    /// Send one hypothesis and its ancestors to another repository that runs `serve`.
    Push {
        /// Address `host:port` of the receiving `serve`.
        #[arg(long)]
        to: String,
        /// Hypothesis id prefix to send.
        #[arg(long)]
        variant: String,
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
    },
    /// Bring one hypothesis and its ancestors from another repository that runs `serve`.
    Fetch {
        /// Address `host:port` of the sending `serve`.
        #[arg(long)]
        from: String,
        /// Full 64-hex hypothesis id to bring.
        #[arg(long)]
        variant: String,
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
    },
    /// Write a frontier hypothesis into a folder or a Git worktree. A hypothesis off the frontier is refused.
    Promote {
        /// Hypothesis id prefix to promote; it must be on the frontier.
        #[arg(long)]
        variant: String,
        /// Folder that receives the files.
        #[arg(long)]
        dest: Option<PathBuf>,
        /// Git worktree that receives the files as a commit.
        #[arg(long)]
        git: Option<PathBuf>,
        /// Human override for a hypothesis off the frontier; needs `--reason`.
        #[arg(long)]
        force: bool,
        /// Why the override is justified; kept with the status it overrode.
        #[arg(long)]
        reason: Option<String>,
        /// External correlation tag written `key=value`; repeat for multiple tags.
        #[arg(long = "ref")]
        refs: Vec<String>,
    },
    /// Read the campaign before you act: frontier, dead ends with reasons, what lacks a measurement, and the next call.
    Context {
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
        /// full: the whole map (default); summary: frontier, dead ends, what to score; tree: one table of every hypothesis
        #[arg(long, value_enum, default_value_t = ViewKind::Full)]
        view: ViewKind,
        /// Rows per table in summary and tree (default 10 and 50)
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..=100_000))]
        limit: Option<u32>,
        /// Tree only: generations shown from the origin (0 is the origin alone)
        #[arg(long)]
        depth: Option<usize>,
        /// Summary and tree only: short (12+ hex, resolvable) or full 64-hex ids (default short)
        #[arg(long, value_enum)]
        ids: Option<Ids>,
    },
    /// Print the commands, when to call each, and a summary of every campaign in this repository.
    Guide,
    /// Print machine-readable binary capabilities: version, schema, transports, tools and features.
    Capabilities,
    /// Run read-only integrity checks on the Parabok repository without modifying any file.
    Doctor,
    /// Export frontier, rejections, promotions and spends as JSON or TSV for governance bridges.
    Export {
        /// Campaign name. Omit to export every campaign in the repository.
        #[arg(long)]
        campaign: Option<String>,
        /// Sections to include: `all`, `frontier`, `rejections`, `promotions`, or `spends`.
        #[arg(long, value_enum, default_value_t = ExportInclude::All)]
        include: ExportInclude,
        /// Only include records created at or after this Unix ms or UTC ISO-8601 timestamp.
        #[arg(long)]
        since: Option<String>,
        /// Only include records matching every given `key=value` correlation tag.
        #[arg(long = "ref")]
        refs: Vec<String>,
        /// Output layout: `json` (default) or `tsv`.
        #[arg(long, value_enum, default_value_t = ExportLayout::Json)]
        layout: ExportLayout,
    },
    /// Print the operational contract for an agent, in the language of this computer.
    Assistant {
        /// Return one document of the contract instead of all of them.
        #[arg(long)]
        part: Option<String>,
    },
    /// Record the tokens an agent spent on a campaign, so the cost shows in `context`.
    Spend {
        /// Campaign name. Optional when the repository has one campaign.
        #[arg(long)]
        campaign: Option<String>,
        /// Tokens spent.
        #[arg(long)]
        tokens: u64,
        /// What the tokens were spent on.
        #[arg(long, default_value = "")]
        note: String,
        /// Who spent them: the agent or model name.
        #[arg(long, default_value = "agent")]
        agent: String,
        /// External correlation tag written `key=value`; repeat for multiple tags.
        #[arg(long = "ref")]
        refs: Vec<String>,
    },
    /// Write the MCP entry of one or all runners into a project, then check that it answers. A person runs it.
    Setup {
        /// Runner to configure: `claude-code`, `opencode`, `antigravity`, `cursor`, `grok`, `codex`, or `all`.
        #[arg(value_enum)]
        runner: Runner,
        /// Project folder that receives the config file. Default: the current folder.
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Command that starts Parabok in stdio mode. Default: `parabok`, found on `PATH`.
        #[arg(long, default_value = "parabok")]
        command: String,
        /// MCP transport to write into the runner config: `stdio` or `http`.
        #[arg(long, value_enum, default_value_t = Transport::Stdio)]
        transport: Transport,
        /// Streamable HTTP MCP URL used when `--transport http` is selected.
        #[arg(long, default_value = "http://127.0.0.1:6589/mcp")]
        url: String,
        /// Run the check and show the file, but write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Open the terminal interface for a person.
    #[cfg(feature = "tui")]
    Tui,
    /// Speak MCP on stdio or Streamable HTTP (`--http`) so an agent can call the tools.
    Mcp {
        /// Optional Streamable HTTP bind address, for example `127.0.0.1:6589`. Omit for stdio.
        #[arg(long)]
        http: Option<String>,
        /// Name of an environment variable holding a bearer token required on HTTP `/mcp`.
        #[arg(long = "bearer-env")]
        bearer_env: Option<String>,
        /// Allow binding `--http` to a non-loopback address (requires `--bearer-env`).
        #[arg(long = "allow-remote")]
        allow_remote: bool,
    },
    /// Serve a read-only web page of the campaigns for a person.
    #[cfg(feature = "web")]
    Web {
        /// Address and port to listen on.
        #[arg(long, default_value = "127.0.0.1:9420")]
        bind: String,
    },
    /// Install the Parabok plugin into an Obsidian vault.
    Obsidian {
        /// Vault folder. Default: `obsidian-vault` inside the repository.
        #[arg(long)]
        vault: Option<PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
pub enum CampaignCommand {
    /// Declare a campaign: a name and the metrics every hypothesis is measured on.
    Create {
        /// Campaign name, for example `search-latency`.
        name: String,
        /// One metric, written `name:higher` or `name:lower`; repeat the flag for each.
        #[arg(long = "metric", required = true)]
        metrics: Vec<String>,
    },
    /// List the campaigns and the metrics each one declares.
    List,
}

pub fn parse() -> Result<Cli> {
    match Cli::try_parse() {
        Ok(cli) => Ok(cli),
        Err(err)
            if err.kind() == clap::error::ErrorKind::DisplayHelp
                || err.kind() == clap::error::ErrorKind::DisplayVersion =>
        {
            let _ = err.print();
            std::process::exit(0);
        }
        Err(err) => Err(coded(&INVALID_USAGE, err.to_string()).ctx("op", "parse")),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    fn lint(command: &clap::Command, path: &str, found: &mut Vec<String>) {
        for arg in command.get_arguments() {
            let id = arg.get_id().as_str();
            if id == "help" || id == "version" {
                continue;
            }
            if arg
                .get_help()
                .is_none_or(|help| help.to_string().trim().len() < 12)
            {
                found.push(format!("{path} --{id}: no help"));
            }
        }
        for sub in command.get_subcommands().filter(|s| s.get_name() != "help") {
            let here = format!("{path} {}", sub.get_name());
            if sub
                .get_about()
                .is_none_or(|about| about.to_string().trim().len() < 12)
            {
                found.push(format!("{here}: no about"));
            }
            lint(sub, &here, found);
        }
    }

    #[test]
    fn every_subcommand_and_argument_has_help_text() {
        let mut found = Vec::new();
        let root = Cli::command();
        assert!(root.get_about().is_some(), "parabok: no about");
        lint(&root, "parabok", &mut found);
        assert!(found.is_empty(), "{found:#?}");
    }
}

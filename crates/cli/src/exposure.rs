// Which commands an agent may run.
use crate::args::Command;

/// Set by the MCP server on every command it runs, so a CLI-only command refuses to start under it.
pub const MCP_ENV: &str = "PARABOK_MCP";

/// Always refused by MCP, even when omitted from a headless build.
pub const MCP_CLI_ONLY: [&str; 6] = ["tui", "web", "serve", "obsidian", "mcp", "setup"];

/// The commands that take over a terminal, open a listener or install files for a person.
pub const CLI_ONLY: &[&str] = &[
    #[cfg(feature = "tui")]
    "tui",
    #[cfg(feature = "web")]
    "web",
    "serve",
    "obsidian",
    "mcp",
    "setup",
];

#[derive(Debug, PartialEq, Eq)]
pub enum Exposure {
    Agent,
    CliOnly,
}

/// No wildcard: a new command does not compile until it is marked here.
pub fn of(command: &Command) -> Exposure {
    match command {
        Command::Init
        | Command::Campaign { .. }
        | Command::Seed { .. }
        | Command::Materialize { .. }
        | Command::Status { .. }
        | Command::Record { .. }
        | Command::Score { .. }
        | Command::Reject { .. }
        | Command::Compare { .. }
        | Command::FileDiff { .. }
        | Command::Frontier { .. }
        | Command::Recall { .. }
        | Command::Why { .. }
        | Command::Backtrack { .. }
        | Command::Pack
        | Command::Push { .. }
        | Command::Fetch { .. }
        | Command::Promote { .. }
        | Command::Context { .. }
        | Command::Guide
        | Command::Capabilities
        | Command::Doctor
        | Command::Export { .. }
        | Command::Assistant { .. }
        | Command::Spend { .. } => Exposure::Agent,
        Command::Serve { .. }
        | Command::Setup { .. }
        | Command::Mcp { .. }
        | Command::Obsidian { .. } => Exposure::CliOnly,
        #[cfg(feature = "tui")]
        Command::Tui => Exposure::CliOnly,
        #[cfg(feature = "web")]
        Command::Web { .. } => Exposure::CliOnly,
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};

    use super::*;
    use crate::args::Cli;

    /// `setup` needs its runner to parse.
    fn words(name: &str) -> Vec<&str> {
        let mut words = vec!["parabok", name];
        if name == "setup" {
            words.push("opencode");
        }
        words
    }

    #[test]
    fn the_cli_only_names_are_the_commands_marked_cli_only() {
        for name in CLI_ONLY {
            let cli = Cli::try_parse_from(words(name)).unwrap();
            assert_eq!(of(&cli.command), Exposure::CliOnly, "{name}");
        }
        let marked = Cli::command()
            .get_subcommands()
            .filter(|sub| sub.get_name() != "help")
            .filter(|sub| {
                Cli::try_parse_from(words(sub.get_name()))
                    .is_ok_and(|cli| of(&cli.command) == Exposure::CliOnly)
            })
            .count();
        assert_eq!(marked, CLI_ONLY.len());
    }
}

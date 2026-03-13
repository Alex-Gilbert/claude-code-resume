mod daemon;
mod index;
mod output;
mod parser;
mod tui;
mod types;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "ccr", about = "Claude Conversation Resume — fuzzy finder for Claude Code sessions")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the background index daemon
    Daemon {
        /// Stop the running daemon
        #[arg(long)]
        stop: bool,
    },
}

fn claude_projects_dir() -> PathBuf {
    dirs::home_dir()
        .expect("could not determine home directory")
        .join(".claude/projects")
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Daemon { stop }) => {
            if stop {
                daemon::stop();
            } else {
                daemon::start(claude_projects_dir());
            }
        }
        None => {
            let projects_dir = claude_projects_dir();

            // Try daemon first, fall back to direct parsing.
            let conversations =
                if let Some(convs) = daemon::client::fetch_from_daemon(&daemon::socket_path()) {
                    convs
                } else {
                    if !projects_dir.exists() {
                        eprintln!("error: {} does not exist", projects_dir.display());
                        std::process::exit(1);
                    }
                    eprintln!("Loading conversations...");
                    parser::parse_all_sessions(&projects_dir)
                };

            if conversations.is_empty() {
                eprintln!("no conversations found");
                std::process::exit(0);
            }

            let index = index::SearchIndex::new(conversations);
            match tui::run(index) {
                Ok(Some(cmd)) => print!("{}", cmd),
                Ok(None) => {}
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}

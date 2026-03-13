mod index;
mod output;
mod parser;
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
                eprintln!("stopping daemon... (not yet implemented)");
            } else {
                eprintln!("starting daemon... (not yet implemented)");
            }
        }
        None => {
            // Direct mode: parse, index, run TUI.
            let projects_dir = claude_projects_dir();
            if !projects_dir.exists() {
                eprintln!("error: {} does not exist", projects_dir.display());
                std::process::exit(1);
            }

            let conversations = parser::parse_all_sessions(&projects_dir);
            if conversations.is_empty() {
                eprintln!("no conversations found");
                std::process::exit(0);
            }

            eprintln!("loaded {} conversations", conversations.len());
            // TUI will be wired in next chunk.
        }
    }
}

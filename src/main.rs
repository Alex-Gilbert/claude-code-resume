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

    /// Search query to filter conversations
    #[arg()]
    query: Option<String>,

    /// Automatically select the top match (I'm feeling lucky)
    #[arg(short, long)]
    lucky: bool,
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

            if cli.lucky {
                let query = cli.query.as_deref().unwrap_or("");
                if query.is_empty() {
                    eprintln!("error: --lucky requires a search query");
                    std::process::exit(1);
                }
                let results = index.search(query);
                if let Some((msg_ref, _)) = results.first() {
                    let conv = index.get_conversation(msg_ref.conversation_idx);
                    let cmd = output::format_resume_command(&conv.cwd, &conv.session_id);
                    print!("{}", cmd);
                } else {
                    eprintln!(
                        "\u{1f340} Luck wasn't on your side — no conversations matched {:?}",
                        query
                    );
                    std::process::exit(1);
                }
            } else {
                match tui::run(index, cli.query) {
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
}

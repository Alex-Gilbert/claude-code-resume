pub mod client;

use crate::parser;
use crate::types::Conversation;
use notify_debouncer_mini::{new_debouncer, DebounceEventResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;

#[derive(Serialize, Deserialize)]
struct ConversationWire {
    session_id: String,
    cwd: String,
    project_name: String,
    timestamp: u64,
    messages: Vec<MessageWire>,
}

#[derive(Serialize, Deserialize)]
struct MessageWire {
    index: usize,
    text: String,
    reply: String,
}

impl From<&Conversation> for ConversationWire {
    fn from(conv: &Conversation) -> Self {
        ConversationWire {
            session_id: conv.session_id.clone(),
            cwd: conv.cwd.clone(),
            project_name: conv.project_name.clone(),
            timestamp: conv.timestamp,
            messages: conv
                .messages
                .iter()
                .map(|m| MessageWire {
                    index: m.index,
                    text: m.text.clone(),
                    reply: m.reply.clone(),
                })
                .collect(),
        }
    }
}

pub fn socket_path() -> PathBuf {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(runtime_dir).join("ccr.sock")
    } else {
        let uid = unsafe { libc::getuid() };
        PathBuf::from(format!("/tmp/ccr-{}.sock", uid))
    }
}

pub fn pid_path() -> PathBuf {
    let mut p = socket_path();
    p.set_extension("pid");
    p
}

#[tokio::main]
pub async fn start(projects_dir: PathBuf) {
    let sock = socket_path();
    let _ = std::fs::remove_file(&sock);

    std::fs::write(pid_path(), std::process::id().to_string()).expect("failed to write PID file");

    let conversations = Arc::new(RwLock::new(parser::parse_all_sessions(&projects_dir)));
    eprintln!(
        "ccr daemon: loaded {} conversations",
        conversations.read().unwrap().len()
    );

    let convs_for_watcher = Arc::clone(&conversations);
    let projects_dir_for_watcher = projects_dir.clone();
    let mut debouncer = new_debouncer(
        Duration::from_secs(2),
        move |res: DebounceEventResult| {
            if res.is_ok() {
                let new_convs = parser::parse_all_sessions(&projects_dir_for_watcher);
                *convs_for_watcher.write().unwrap() = new_convs;
                eprintln!("ccr daemon: reloaded index");
            }
        },
    )
    .expect("failed to create file watcher");

    debouncer
        .watcher()
        .watch(&projects_dir, notify::RecursiveMode::Recursive)
        .expect("failed to watch projects directory");

    let listener = UnixListener::bind(&sock).expect("failed to bind socket");
    eprintln!("ccr daemon: listening on {}", sock.display());

    loop {
        if let Ok((stream, _)) = listener.accept().await {
            let convs = Arc::clone(&conversations);
            tokio::spawn(async move {
                let (reader, mut writer) = stream.into_split();
                let mut buf_reader = BufReader::new(reader);
                let mut line = String::new();

                if buf_reader.read_line(&mut line).await.is_ok() {
                    let line = line.trim();
                    if line.starts_with("DUMP") {
                        let json_lines: Vec<String> = {
                            let convs = convs.read().unwrap();
                            convs
                                .iter()
                                .filter_map(|conv| {
                                    let wire: ConversationWire = conv.into();
                                    serde_json::to_string(&wire).ok()
                                })
                                .collect()
                        };

                        for json in &json_lines {
                            let _ = writer.write_all(format!("{}\n", json).as_bytes()).await;
                        }
                        let _ = writer.write_all(b"END\n").await;
                    }
                }
            });
        }
    }
}

pub fn stop() {
    let pid_file = pid_path();
    if let Ok(pid_str) = std::fs::read_to_string(&pid_file) {
        if let Ok(pid) = pid_str.trim().parse::<i32>() {
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
            let _ = std::fs::remove_file(pid_file);
            let _ = std::fs::remove_file(socket_path());
            eprintln!("ccr daemon: stopped (pid {})", pid);
        }
    } else {
        eprintln!("ccr daemon: not running");
    }
}

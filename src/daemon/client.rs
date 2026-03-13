use crate::types::{Conversation, Message};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

#[derive(Deserialize)]
struct ConversationWire {
    session_id: String,
    cwd: String,
    project_name: String,
    timestamp: u64,
    messages: Vec<MessageWire>,
}

#[derive(Deserialize)]
struct MessageWire {
    index: usize,
    text: String,
    reply: String,
}

/// Try to connect to the daemon and fetch all conversations.
/// Returns None if the daemon is not running or connection fails.
pub fn fetch_from_daemon(socket_path: &Path) -> Option<Vec<Conversation>> {
    let mut stream = UnixStream::connect(socket_path).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;

    stream.write_all(b"DUMP v1\n").ok()?;

    let reader = BufReader::new(stream);
    let mut conversations = Vec::new();

    for line in reader.lines() {
        let line = line.ok()?;
        if line == "END" {
            break;
        }
        if let Ok(wire) = serde_json::from_str::<ConversationWire>(&line) {
            conversations.push(Conversation {
                session_id: wire.session_id,
                cwd: wire.cwd,
                project_name: wire.project_name,
                timestamp: wire.timestamp,
                messages: wire
                    .messages
                    .into_iter()
                    .map(|m| Message {
                        index: m.index,
                        text: m.text,
                        reply: m.reply,
                    })
                    .collect(),
            });
        }
    }

    Some(conversations)
}

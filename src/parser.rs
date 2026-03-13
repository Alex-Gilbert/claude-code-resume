// src/parser.rs
use crate::types::{Conversation, Message};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Extract text content from a message's content field.
/// Handles both plain string and array-of-content-blocks formats.
fn extract_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|block| {
                if block.get("type")?.as_str()? == "text" {
                    block.get("text")?.as_str().map(|s| s.to_string())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Parse a single JSONL file into a Conversation.
/// Returns None if the file has no user messages or can't be read.
pub fn parse_session(path: &Path) -> Option<Conversation> {
    let session_id = path.file_stem()?.to_str()?.to_string();
    let timestamp = path
        .metadata()
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();

    let content = fs::read_to_string(path).ok()?;
    let mut cwd = String::new();
    let mut messages: Vec<Message> = Vec::new();

    // Collect all records first so we can look ahead for assistant replies.
    let records: Vec<Value> = content
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();

    let mut msg_index: usize = 0;
    let mut i = 0;
    while i < records.len() {
        let record = &records[i];

        // Extract cwd from the first record that has it.
        if cwd.is_empty() {
            if let Some(c) = record.get("cwd").and_then(|v| v.as_str()) {
                if !c.is_empty() {
                    cwd = c.to_string();
                }
            }
        }

        // Skip meta messages (system-generated, not real user input).
        if record.get("isMeta").and_then(|v| v.as_bool()) == Some(true) {
            i += 1;
            continue;
        }

        // Check for user message.
        if record.get("type").and_then(|v| v.as_str()) == Some("user") {
            if let Some(msg) = record.get("message") {
                if msg.get("role").and_then(|v| v.as_str()) == Some("user") {
                    if let Some(content_val) = msg.get("content") {
                        let text = extract_text(content_val);
                        // Skip empty messages and command messages (e.g. /clear, /compact).
                        if !text.is_empty() && !text.starts_with("<command-name>") {
                            // Look ahead for the next assistant text reply.
                            let reply = find_next_assistant_reply(&records, i + 1);
                            messages.push(Message {
                                index: msg_index,
                                text,
                                reply,
                            });
                            msg_index += 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }

    if messages.is_empty() {
        return None;
    }

    let project_name = Path::new(&cwd)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_string();

    Some(Conversation {
        session_id,
        cwd,
        project_name,
        timestamp,
        messages,
    })
}

/// Scan forward from `start` to find the next assistant message with text content.
fn find_next_assistant_reply(records: &[Value], start: usize) -> String {
    for record in &records[start..] {
        if record.get("type").and_then(|v| v.as_str()) == Some("assistant") {
            if let Some(msg) = record.get("message") {
                if msg.get("role").and_then(|v| v.as_str()) == Some("assistant") {
                    if let Some(content_val) = msg.get("content") {
                        let text = extract_text(content_val);
                        if !text.is_empty() {
                            return text;
                        }
                    }
                }
            }
        }
        // Stop if we hit another real user message (skip meta records).
        if record.get("type").and_then(|v| v.as_str()) == Some("user") {
            if record.get("isMeta").and_then(|v| v.as_bool()) == Some(true) {
                continue;
            }
            if let Some(msg) = record.get("message") {
                if msg.get("role").and_then(|v| v.as_str()) == Some("user") {
                    break;
                }
            }
        }
    }
    String::new()
}

/// Parse all JSONL files in the Claude projects directory.
/// Returns conversations sorted by mtime descending.
pub fn parse_all_sessions(projects_dir: &Path) -> Vec<Conversation> {
    let pattern = projects_dir.join("*/*.jsonl");
    let pattern_str = pattern.to_str().unwrap_or("");

    let mut conversations: Vec<Conversation> = glob::glob(pattern_str)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .filter_map(|path| parse_session(&path))
        .collect();

    // Sort by timestamp descending (most recent first).
    conversations.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    conversations
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    #[test]
    fn test_parse_valid_session() {
        let conv = parse_session(&fixture("valid_session.jsonl")).unwrap();
        assert_eq!(conv.session_id, "valid_session");
        assert_eq!(conv.cwd, "/Users/alex/dev/reepi");
        assert_eq!(conv.project_name, "reepi");
        assert_eq!(conv.messages.len(), 2);

        assert_eq!(conv.messages[0].index, 0);
        assert_eq!(conv.messages[0].text, "fix the auth login flow");
        assert!(conv.messages[0]
            .reply
            .contains("token refresh middleware"));

        assert_eq!(conv.messages[1].index, 1);
        assert_eq!(conv.messages[1].text, "the token refresh is broken too");
        // Reply should only contain text blocks, not thinking or tool_use.
        assert_eq!(conv.messages[1].reply, "Looking at the refresh logic now.");
    }

    #[test]
    fn test_parse_malformed_session_skips_bad_lines() {
        let conv = parse_session(&fixture("malformed_session.jsonl")).unwrap();
        assert_eq!(conv.messages.len(), 2);
        assert_eq!(conv.messages[0].text, "hello");
        assert_eq!(conv.messages[0].reply, "Hi there!");
        assert_eq!(conv.messages[1].text, "thanks");
    }

    #[test]
    fn test_parse_mixed_content_extracts_text_blocks() {
        let conv = parse_session(&fixture("mixed_content.jsonl")).unwrap();
        assert_eq!(conv.messages.len(), 1);
        assert_eq!(conv.messages[0].text, "implement the dashboard");
        assert!(conv.messages[0]
            .reply
            .contains("dashboard component"));
    }

    #[test]
    fn test_parse_filters_meta_and_command_messages() {
        let conv = parse_session(&fixture("meta_and_commands.jsonl")).unwrap();
        assert_eq!(conv.messages.len(), 1);
        assert_eq!(conv.messages[0].text, "real user question");
    }

    #[test]
    fn test_extract_text_plain_string() {
        let val = Value::String("hello world".to_string());
        assert_eq!(extract_text(&val), "hello world");
    }

    #[test]
    fn test_extract_text_content_blocks() {
        let val = serde_json::json!([
            {"type": "thinking", "thinking": "hmm"},
            {"type": "text", "text": "first"},
            {"type": "tool_use", "id": "t1", "name": "read", "input": {}},
            {"type": "text", "text": "second"}
        ]);
        assert_eq!(extract_text(&val), "first\nsecond");
    }
}
